/* mc-web-manager UI add-on: install progress (served by nginx).
 * Replaces the panel's "Creating Server" progress window:
 *  - no empty terminal box
 *  - an x button; closing moves progress to a small "Downloading..." card at the bottom-left
 *    (bottom of the sidebar), click it to reopen
 *  - keeps tracking until the install really finishes (the panel's window gave up after 2 min)
 *  - when done: refreshes the server list, shows a toast; errors are shown, not hidden
 *  - survives a page reload (remembers the install in localStorage)
 */
(function () {
  'use strict';
  if (typeof window.apiFetch !== 'function') return;
  var KEY = 'msm_install';

  var css = document.createElement('style');
  css.textContent = [
    '#progressModal{display:none!important}',
    '.msmip-ov{position:fixed;inset:0;background:rgba(0,0,0,.6);display:flex;align-items:center;justify-content:center;z-index:9000;padding:1rem}',
    '.msmip-dlg{position:relative;background:#222222;border:1px solid #383838;border-radius:12px;width:100%;max-width:440px;padding:1.4rem 1.5rem;color:#f2f2f2;box-shadow:0 20px 50px rgba(0,0,0,.5)}',
    '.msmip-dlg h3{margin:0 2rem .35rem 0;font-size:1.1rem}',
    '.msmip-sub{color:#9b9b9b;font-size:.85rem;margin-bottom:1.1rem}',
    '.msmip-x{position:absolute;top:.8rem;right:.8rem;width:30px;height:30px;border-radius:6px;border:none;background:none;color:#9b9b9b;cursor:pointer;display:grid;place-items:center}',
    '.msmip-x:hover{background:#2c2c2c;color:#f2f2f2}',
    '.msmip-step{font-size:.9rem;margin-bottom:.5rem;min-height:1.2em}',
    '.msmip-bar{height:8px;background:#2c2c2c;border-radius:4px;overflow:hidden}',
    '.msmip-bar>div{height:100%;width:2%;background:#22c55e;border-radius:4px;transition:width .4s}',
    '.msmip-meta{display:flex;justify-content:space-between;font-size:.8rem;color:#9b9b9b;margin-top:.45rem}',
    '.msmip-note{font-size:.8rem;color:#9b9b9b;margin-top:1rem}',
    '.msmip-err .msmip-bar>div{background:#ef4444}',
    '.msmip-err .msmip-step{color:#ef4444}',
    '.msmip-ok .msmip-step{color:#22c55e}',
    '#msmipCard{position:fixed;left:16px;bottom:16px;width:228px;box-sizing:border-box;background:#222222;border:1px solid #383838;border-radius:8px;padding:.6rem .7rem;z-index:8000;cursor:pointer;color:#f2f2f2;box-shadow:0 8px 24px rgba(0,0,0,.35)}',
    '#msmipCard:hover{border-color:#22c55e}',
    '#msmipCard .t{display:flex;align-items:center;gap:.45rem;font-size:.8rem;font-weight:600}',
    '#msmipCard .t span:last-child{margin-left:auto;color:#9b9b9b;font-weight:400}',
    '#msmipCard .s{font-size:.72rem;color:#9b9b9b;margin:.25rem 0 .4rem;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}',
    '#msmipCard .msmip-bar{height:4px}',
    '#msmipCard .spin{width:10px;height:10px;border:2px solid #22c55e;border-right-color:transparent;border-radius:50%;animation:msmipSpin .8s linear infinite;flex:none}',
    '#msmipCard.done .spin{animation:none;border-color:#22c55e;background:#22c55e}',
    '#msmipCard.error .spin{animation:none;border-color:#ef4444;background:#ef4444}',
    '#msmipCard.error .msmip-bar>div{background:#ef4444}',
    '@keyframes msmipSpin{to{transform:rotate(360deg)}}'
  ].join('\n');
  document.head.appendChild(css);

  var X = '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>';
  var job = null;          // {id, name, started}
  var timer = null;
  var last = { step: 'Starting…', pct: 0, dl: 0, tot: 0 };
  var state = 'running';  // running | done | error
  var misses = 0;
  var firstSnap = null;   // first progress record seen for this job
  var changed = false;    // has the record changed since we started? (panel keeps stale records per name)

  function store(v) { try { v ? localStorage.setItem(KEY, JSON.stringify(v)) : localStorage.removeItem(KEY); } catch (e) {} }
  function load() { try { return JSON.parse(localStorage.getItem(KEY) || 'null'); } catch (e) { return null; } }
  function mb(n) { var m = n / 1048576; return m >= 1 ? m.toFixed(1) + ' MB' : Math.max(0, Math.round(n / 1024)) + ' KB'; }
  function el(tag, cls, text) { var e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; }

  // ---------- big window ----------
  function openModal() {
    closeCard();
    if (document.getElementById('msmipOv')) return;
    var ov = el('div', 'msmip-ov'); ov.id = 'msmipOv';
    var d = el('div', 'msmip-dlg'); d.setAttribute('role', 'dialog'); d.setAttribute('aria-modal', 'true');
    var x = el('button', 'msmip-x'); x.type = 'button'; x.innerHTML = X; x.title = 'Close (keeps installing)'; x.setAttribute('aria-label', 'Close, installation continues');
    x.addEventListener('click', minimize);
    d.appendChild(x);
    d.appendChild(el('h3', '', 'Installing ' + job.name));
    d.appendChild(el('div', 'msmip-sub', 'Big modpacks can take several minutes.'));
    var step = el('div', 'msmip-step'); step.id = 'msmipStep'; d.appendChild(step);
    var bar = el('div', 'msmip-bar'); var fill = el('div'); fill.id = 'msmipFill'; bar.appendChild(fill); d.appendChild(bar);
    var meta = el('div', 'msmip-meta'); var a = el('span'); a.id = 'msmipBytes'; var b = el('span'); b.id = 'msmipPct'; meta.appendChild(a); meta.appendChild(b); d.appendChild(meta);
    d.appendChild(el('div', 'msmip-note', 'You can close this window. Progress stays in the bottom-left corner.'));
    ov.appendChild(d);
    ov.addEventListener('mousedown', function (e) { if (e.target === ov) minimize(); });
    document.body.appendChild(ov);
    document.addEventListener('keydown', escClose, true);
    x.focus();
    render();
  }
  function escClose(e) { if (e.key === 'Escape' && document.getElementById('msmipOv')) { e.preventDefault(); minimize(); } }
  function closeModal() {
    var ov = document.getElementById('msmipOv'); if (ov) ov.remove();
    document.removeEventListener('keydown', escClose, true);
  }
  function minimize() { closeModal(); if (job) openCard(); }

  // ---------- small card ----------
  function openCard() {
    if (document.getElementById('msmipCard')) { render(); return; }
    var c = el('div'); c.id = 'msmipCard'; c.setAttribute('role', 'button'); c.tabIndex = 0;
    c.title = 'Show install progress';
    var t = el('div', 't'); t.appendChild(el('span', 'spin')); var n = el('span'); n.id = 'msmipCardTitle'; t.appendChild(n); var p = el('span'); p.id = 'msmipCardPct'; t.appendChild(p);
    c.appendChild(t);
    var s = el('div', 's'); s.id = 'msmipCardStep'; c.appendChild(s);
    var bar = el('div', 'msmip-bar'); var fill = el('div'); fill.id = 'msmipCardFill'; bar.appendChild(fill); c.appendChild(bar);
    c.addEventListener('click', function () { if (state === 'running') openModal(); else finishUi(true); });
    c.addEventListener('keydown', function (e) { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); c.click(); } });
    document.body.appendChild(c);
    render();
  }
  function closeCard() { var c = document.getElementById('msmipCard'); if (c) c.remove(); }

  function render() {
    var pct = Math.max(0, Math.min(100, Math.round(last.pct || 0)));
    var bytes = last.tot > 0 ? mb(last.dl) + ' / ' + mb(last.tot) : '';
    var set = function (id, v) { var e = document.getElementById(id); if (e) e.textContent = v; };
    var w = function (id, v) { var e = document.getElementById(id); if (e) e.style.width = v + '%'; };
    set('msmipStep', last.step); set('msmipBytes', bytes); set('msmipPct', pct + '%'); w('msmipFill', Math.max(2, pct));
    var dlg = document.querySelector('#msmipOv .msmip-dlg');
    if (dlg) { dlg.classList.toggle('msmip-err', state === 'error'); dlg.classList.toggle('msmip-ok', state === 'done'); }
    var card = document.getElementById('msmipCard');
    if (card) {
      card.classList.toggle('done', state === 'done'); card.classList.toggle('error', state === 'error');
      set('msmipCardTitle', state === 'done' ? 'Installed ' + job.name : state === 'error' ? 'Install failed' : 'Downloading ' + job.name);
      set('msmipCardPct', state === 'running' ? pct + '%' : '');
      set('msmipCardStep', state === 'error' ? last.step.replace(/^Error:\s*/, '') : last.step);
      w('msmipCardFill', state === 'running' ? Math.max(2, pct) : 100);
    }
  }

  // ---------- polling ----------
  function start(j, showModal) {
    job = j; state = 'running'; misses = 0; firstSnap = null; changed = false; last = { step: 'Starting…', pct: 0, dl: 0, tot: 0 };
    store(job);
    clearInterval(timer);
    timer = setInterval(poll, 1000);
    if (showModal) openModal(); else openCard();
    poll();
  }
  async function poll() {
    if (!job) return;
    try {
      var r = await window.apiFetch('/servers/' + encodeURIComponent(job.id) + '/creation-progress');
      if (!r.ok) { if (++misses > 45) finish('done', 'Finished'); return; }
      misses = 0;
      var p = await r.json();
      // The panel never resets a server's progress record, so a new install under a
      // reused name starts with the old record (often done:true). Only trust "done"
      // once the record has changed, and never while it still says it's working.
      var snap = JSON.stringify([p.progress, p.downloaded, p.total, p.pct, p.done]);
      if (firstSnap === null) firstSnap = snap; else if (snap !== firstSnap) changed = true;
      var busy = /download|install|extract|fetch|start|creat|copy|unpack/i.test(p.progress || '');
      var errored = /^error/i.test(p.progress || '');
      var finished = p.done && changed && (errored || !busy);
      var tot = p.total || 0, dl = p.downloaded || 0;
      last = { step: p.progress || last.step, pct: p.pct != null ? p.pct : (tot ? dl * 100 / tot : last.pct), dl: dl, tot: tot };
      if (finished) {
        if (errored) finish('error', p.progress);
        else finish('done', 'Installed. Server is ready.');
      } else render();
    } catch (e) { /* keep trying */ }
  }
  function finish(kind, step) {
    clearInterval(timer); timer = null;
    state = kind; last.step = step; if (kind === 'done') last.pct = 100;
    store(null);
    render();
    if (typeof window.loadServers === 'function') { window.loadServers(); setTimeout(window.loadServers, 2500); }
    if (typeof window.msmToast === 'function') {
      window.msmToast(kind === 'done' ? job.name + ' is installed' : 'Install of ' + job.name + ' failed: ' + step.replace(/^Error:\s*/, ''), kind === 'done' ? 'ok' : 'error');
    }
    if (kind === 'done') setTimeout(function () { finishUi(false); }, 4000);
  }
  function finishUi(force) {
    if (state === 'running') return;
    closeModal(); closeCard();
    if (force || state === 'done') job = null;
  }

  // ---------- hook the panel ----------
  // remember which server the Create button is about to make
  var origSubmit = window.submitCreateServer;
  if (typeof origSubmit === 'function') {
    window.submitCreateServer = function () {
      var n = document.getElementById('createName');
      var name = n ? n.value.trim() : '';
      window.__msmPendingInstall = name ? { id: name.replace(/ /g, '-').toLowerCase(), name: name, started: Date.now() } : null;
      return origSubmit.apply(this, arguments);
    };
  }
  // when the panel opens its progress window, take over with ours
  new MutationObserver(function (muts) {
    for (var i = 0; i < muts.length; i++) {
      for (var k = 0; k < muts[i].addedNodes.length; k++) {
        var nd = muts[i].addedNodes[k];
        if (nd.id === 'progressModal') nd.style.setProperty('display', 'none', 'important');
        if (nd.id === 'progressModal' && window.__msmPendingInstall) {
          var j = window.__msmPendingInstall; window.__msmPendingInstall = null;
          start(j, true);
        }
      }
    }
  }).observe(document.body, { childList: true });

  // resume after a page reload
  var saved = load();
  if (saved && saved.id && Date.now() - (saved.started || 0) < 2 * 3600 * 1000) start(saved, false);
  else store(null);

  window.msmInstallProgress = { start: start }; // for testing
})();
