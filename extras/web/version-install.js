/* mc-web-manager UI add-on: installing a chosen modpack version (served by nginx).
 * Replaces the Update tab's "Install" buttons (installVersion) so that:
 *  - a themed confirm dialog is shown instead of the browser popup
 *  - the msm-updater service does the work server-side (survives page reloads):
 *    backup, stop if running, install that version, re-apply server-pack fixes, start again
 *  - progress shows in a bottom-left card (step + elapsed time); click it for the big window
 */
(function () {
  'use strict';
  if (typeof serverId === 'undefined' || typeof window.installVersion !== 'function') return;
  var SID = serverId, API = '/__msm/api/schedule/' + encodeURIComponent(SID);

  var css = document.createElement('style');
  css.textContent = [
    '#msmVerCard{position:fixed;left:16px;bottom:16px;width:228px;box-sizing:border-box;background:#222;border:1px solid #383838;border-radius:8px;padding:.6rem .7rem;z-index:8000;cursor:pointer;color:#f2f2f2;box-shadow:0 8px 24px rgba(0,0,0,.35)}',
    '#msmVerCard:hover{border-color:#22c55e}',
    '#msmVerCard .t{display:flex;align-items:center;gap:.45rem;font-size:.8rem;font-weight:600}',
    '#msmVerCard .t span:last-child{margin-left:auto;color:#9b9b9b;font-weight:400;font-family:ui-monospace,Menlo,Consolas,monospace;font-size:.72rem}',
    '#msmVerCard .s{font-size:.72rem;color:#9b9b9b;margin:.25rem 0 .4rem;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}',
    '.msmv-bar{height:4px;background:#2c2c2c;border-radius:3px;overflow:hidden;position:relative}',
    '.msmv-bar>div{position:absolute;top:0;bottom:0;width:35%;background:#22c55e;border-radius:3px;animation:msmvSlide 1.3s ease-in-out infinite}',
    '.msmv-big .msmv-bar{height:8px}',
    '.done .msmv-bar>div,.msmv-ok .msmv-bar>div{animation:none;left:0;width:100%}',
    '.error .msmv-bar>div,.msmv-err .msmv-bar>div{animation:none;left:0;width:100%;background:#ef4444}',
    '#msmVerCard .spin{width:10px;height:10px;border:2px solid #22c55e;border-right-color:transparent;border-radius:50%;animation:msmvSpin .8s linear infinite;flex:none}',
    '#msmVerCard.done .spin{animation:none;background:#22c55e}#msmVerCard.error .spin{animation:none;border-color:#ef4444;background:#ef4444}',
    '.msmv-err .msmip-step{color:#ef4444}.msmv-ok .msmip-step{color:#22c55e}',
    '@keyframes msmvSlide{0%{left:-35%}100%{left:100%}}',
    '@keyframes msmvSpin{to{transform:rotate(360deg)}}'
  ].join('\n');
  document.head.appendChild(css);

  var X = '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>';
  var job = null;      // {label, started}
  var state = 'running', step = 'Starting…', result = '', timer = null;

  function token() { try { return localStorage.getItem('token') || ''; } catch (e) { return ''; } }
  function api(method, path, body) {
    return fetch(API + (path || ''), { method: method, headers: Object.assign({ 'Authorization': 'Bearer ' + token() }, body ? { 'Content-Type': 'application/json' } : {}), body: body ? JSON.stringify(body) : undefined })
      .then(function (r) { return r.json().catch(function () { return {}; }).then(function (j) { if (!r.ok) throw new Error(j.error || ('HTTP ' + r.status)); return j; }); });
  }
  function el(tag, cls, text) { var e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; }
  function pad(n) { return String(n).padStart(2, '0'); }
  function elapsed() { var s = Math.max(0, Math.floor(Date.now() / 1000 - (job ? job.started : 0))); return Math.floor(s / 60) + ':' + pad(s % 60); }
  function bar() { var b = el('div', 'msmv-bar'); b.appendChild(el('div')); return b; }

  function openCard() {
    if (document.getElementById('msmVerCard')) return render();
    var c = el('div'); c.id = 'msmVerCard'; c.setAttribute('role', 'button'); c.tabIndex = 0; c.title = 'Show install progress';
    var t = el('div', 't'); t.appendChild(el('span', 'spin')); t.appendChild(el('span', '', '')).id = 'msmvTitle'; t.appendChild(el('span', '', '')).id = 'msmvTime';
    c.appendChild(t); c.appendChild(el('div', 's')).id = 'msmvStep'; c.appendChild(bar());
    c.addEventListener('click', function () { if (state === 'running') openModal(); else close(); });
    c.addEventListener('keydown', function (e) { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); c.click(); } });
    document.body.appendChild(c); render();
  }
  function openModal() {
    if (document.getElementById('msmvOv')) return;
    var card = document.getElementById('msmVerCard'); if (card) card.remove();
    var ov = el('div', 'msmip-ov'); ov.id = 'msmvOv';
    var d = el('div', 'msmip-dlg msmv-big'); d.setAttribute('role', 'dialog'); d.setAttribute('aria-modal', 'true');
    var x = el('button', 'msmip-x'); x.type = 'button'; x.innerHTML = X; x.setAttribute('aria-label', 'Close, installation continues'); x.addEventListener('click', minimize);
    d.appendChild(x); d.appendChild(el('h3', '', 'Installing ' + job.label));
    d.appendChild(el('div', 'msmip-sub', 'Backup, stop, install, start. Big modpacks can take several minutes.'));
    d.appendChild(el('div', 'msmip-step')).id = 'msmvBigStep'; d.appendChild(bar());
    var meta = el('div', 'msmip-meta'); meta.appendChild(el('span', '', 'Elapsed')); meta.appendChild(el('span', '', '')).id = 'msmvBigTime'; d.appendChild(meta);
    d.appendChild(el('div', 'msmip-note', 'You can close this window or reload the page. The install keeps going on the server.'));
    ov.appendChild(d); ov.addEventListener('mousedown', function (e) { if (e.target === ov) minimize(); });
    document.body.appendChild(ov); document.addEventListener('keydown', esc, true); x.focus(); render();
  }
  function esc(e) { if (e.key === 'Escape' && document.getElementById('msmvOv')) { e.preventDefault(); minimize(); } }
  function minimize() { var ov = document.getElementById('msmvOv'); if (ov) ov.remove(); document.removeEventListener('keydown', esc, true); if (job) openCard(); }
  function close() { var ov = document.getElementById('msmvOv'); if (ov) ov.remove(); var c = document.getElementById('msmVerCard'); if (c) c.remove(); document.removeEventListener('keydown', esc, true); job = null; }

  function render() {
    if (!job) return;
    var set = function (id, v) { var e = document.getElementById(id); if (e) e.textContent = v; };
    var c = document.getElementById('msmVerCard');
    if (c) { c.classList.toggle('done', state === 'done'); c.classList.toggle('error', state === 'error'); }
    set('msmvTitle', state === 'done' ? 'Installed ' + job.label : state === 'error' ? 'Install failed' : 'Installing ' + job.label);
    set('msmvTime', state === 'running' ? elapsed() : '');
    set('msmvStep', state === 'running' ? step : result);
    set('msmvBigStep', state === 'running' ? step : result); set('msmvBigTime', elapsed());
    var d = document.querySelector('#msmvOv .msmip-dlg'); if (d) { d.classList.toggle('msmv-ok', state === 'done'); d.classList.toggle('msmv-err', state === 'error'); }
  }

  function poll() {
    api('GET').then(function (d) {
      if (!job) return;
      if (d.running) { step = d.status || step; render(); return; }
      var h = (d.history || [])[0] || {};
      var ok = h.kind === 'ok' && h.t >= job.started - 5;
      state = ok ? 'done' : 'error';
      result = h.t >= job.started - 5 ? h.text : 'Finished';
      clearInterval(timer); timer = null;
      var ov = document.getElementById('msmvOv'); if (ov) ov.remove(); openCard(); render();
      if (window.msmToast) window.msmToast(ok ? job.label + ' installed' : 'Install of ' + job.label + ' failed', ok ? 'ok' : 'error');
      if (typeof window.checkAllUpdates === 'function') window.checkAllUpdates();
      var vs = document.getElementById('versionSelector'); if (vs) vs.style.display = 'none';
      if (ok) setTimeout(function () { if (state === 'done') close(); }, 5000);
    }).catch(function () {});
  }
  function track(label, started, big) {
    job = { label: label, started: started }; state = 'running'; step = 'Starting…'; result = '';
    clearInterval(timer); timer = setInterval(function () { render(); }, 1000);
    clearInterval(track.p); track.p = setInterval(function () { if (job && state === 'running') poll(); }, 2000);
    if (big) openModal(); else openCard();
    poll();
  }

  window.installVersion = async function (event, fileId) {
    var btn = event && event.target, row = btn && btn.parentElement;
    var strong = row && row.querySelector('strong');
    var label = (strong ? strong.textContent : 'version ' + fileId).replace(/\.zip$/i, '');
    var ok = window.msmConfirm ? await window.msmConfirm({
      title: 'Install ' + label + '?',
      message: 'This replaces the server’s modpack files with **' + label + '**. The world is kept. A backup is made first, and the server is stopped while installing and started again afterwards if it was running.',
      confirmText: 'Install', danger: false
    }) : window.confirm('Install ' + label + '?');
    if (!ok) return;
    try {
      await api('POST', '/install/' + encodeURIComponent(fileId), { label: label });
      track(label, Math.floor(Date.now() / 1000), false);
    } catch (e) {
      if (window.msmToast) window.msmToast('Couldn’t start the install: ' + e.message, 'error'); else alert(e.message);
    }
  };

  // resume after a page reload
  (window.__msmSchedFirst || api('GET')).then(function (d) {
    if (d.running && d.job && d.job.type === 'version' && !d.job.finished) track(d.job.label, d.job.started, false);
  }).catch(function () {});
})();
