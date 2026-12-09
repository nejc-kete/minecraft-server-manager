/* mc-web-manager UI add-on: better Backup tab.
 * Summary line, auto-backup settings on one line that saves by itself, readable
 * backup names with labels (Manual / Before update / Before restore / Automatic),
 * download, and restore/delete through the styled confirm. "Back up now" asks
 * Minecraft to save the world first when the server is running.
 * Labels live in msm-updater (/__msm/api/backups/<id>/labels). Text only, never HTML.
 */
(function () {
  'use strict';
  var sec = document.getElementById('section-backup');
  if (!sec || typeof window.apiFetch !== 'function') return;
  var oldWrap = sec.firstElementChild;
  if (!oldWrap) return;

  var css = document.createElement('style');
  css.textContent = [
    '#msmBk{padding:1rem;font-size:.9rem}',
    '#msmBk .top{display:flex;align-items:center;gap:1rem;flex-wrap:wrap}',
    '#msmBk h3{margin:0}',
    '#msmBk .mut{color:var(--text-muted);font-size:.8rem}',
    '#msmBk .set{display:flex;align-items:center;gap:.5rem;flex-wrap:wrap;margin-top:1rem}',
    '#msmBk .set input{background:var(--bg-dark);border:1px solid var(--border);border-radius:6px;color:var(--text);font-family:ui-monospace,Menlo,Consolas,monospace;font-size:.85rem;padding:.35rem .55rem;outline:0}',
    '#msmBk .set input:focus{border-color:var(--accent-green)}#msmBk .set input.bad{border-color:var(--accent-red)}',
    '#msmBk #bkIv{width:150px}#msmBk #bkKeep{width:56px;text-align:center}',
    '#msmBk #bkStat{margin-left:auto}#msmBk #bkStat.ok{color:var(--accent-green)}#msmBk #bkStat.bad{color:var(--accent-red)}',
    '#msmBk .sh{font-size:.8rem;font-weight:600;color:var(--text-muted);margin:1.25rem 0 .25rem;padding-bottom:.4rem;border-bottom:1px solid var(--border)}',
    '#msmBk .it{display:flex;align-items:center;gap:.85rem;padding:.7rem .25rem;border-bottom:1px solid #2a2a2a}',
    '#msmBk .it:last-child{border-bottom:0}',
    '#msmBk .it .ic{color:var(--text-muted);display:flex}',
    '#msmBk .nm{display:flex;align-items:center;gap:.5rem;flex-wrap:wrap}',
    '#msmBk .tag{font-size:.7rem;padding:.1rem .55rem;border-radius:999px;border:1px solid var(--border);color:var(--text-muted);white-space:nowrap}',
    '#msmBk .tag.u{border-color:rgba(129,140,248,.4);color:#a5b4fc}#msmBk .tag.r{border-color:rgba(251,191,36,.4);color:#fbbf24}#msmBk .tag.a{border-color:rgba(34,197,94,.4);color:#4ade80}',
    '#msmBk .ac{display:flex;gap:.4rem;margin-left:auto;flex-shrink:0}',
    '#msmBk .ib{display:inline-flex;align-items:center;justify-content:center;gap:.3rem;height:32px;min-width:32px;padding:0 .65rem;background:transparent;border:1px solid var(--border);border-radius:6px;color:var(--text-muted);cursor:pointer;font:inherit;font-size:.8rem;text-decoration:none}',
    '#msmBk .ib:hover{color:var(--text);border-color:#4a4a4a}#msmBk .ib.g{color:var(--accent-green)}#msmBk .ib.r{color:var(--accent-red)}',
    '#msmBk .ib[disabled]{opacity:.5;cursor:default}',
    '#msmBk .empty{padding:1.5rem .25rem;color:var(--text-muted)}',
    '@media(max-width:600px){#msmBk .it{flex-wrap:wrap}#msmBk .ac{margin-left:0}}'
  ].join('\n');
  document.head.appendChild(css);

  var P = {
    plus: '<path d="M12 5v14M5 12h14"/>',
    box: '<path d="M3 7l9-4l9 4v10l-9 4l-9-4z M3 7l9 4l9-4 M12 11v10"/>',
    dl: '<path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2M7 11l5 5l5-5M12 4v12"/>',
    trash: '<path d="M4 7h16M10 11v6M14 11v6M5 7l1 12a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2l1-12M9 7V4h6v3"/>'
  };
  function ic(n, s) { return '<svg width="' + (s || 16) + '" height="' + (s || 16) + '" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' + P[n] + '</svg>'; }

  var ui = document.createElement('div');
  ui.id = 'msmBk';
  ui.innerHTML =
    '<div class="top"><div><h3>Backups</h3><div class="mut" id="bkSum">Loading…</div></div>' +
    '<button class="btn btn-primary" id="bkNow" type="button" style="margin-left:auto;display:inline-flex;align-items:center;gap:.4rem">' + ic('plus') + '<span>Back up now</span></button></div>' +
    '<div class="set"><span>Back up every</span><input id="bkIv" spellcheck="false" autocomplete="off" placeholder="1d:00h:00m:00s" aria-label="Backup interval">' +
    '<span>· keep the newest</span><input id="bkKeep" type="number" min="1" max="50" aria-label="Backups to keep">' +
    '<span class="mut">(0d:00h:00m:00s = off)</span><span class="mut" id="bkStat"></span></div>' +
    '<div class="sh">Newest first</div><div id="bkList"><div class="empty">Loading…</div></div>';
  oldWrap.style.display = 'none';
  sec.insertBefore(ui, oldWrap);

  var $ = function (id) { return document.getElementById(id); };
  var tok = function () { try { return localStorage.getItem('token') || ''; } catch (e) { return ''; } };
  var toast = function (t, k) { if (window.msmToast) window.msmToast(t, k); };
  var pad = function (n) { return (n < 10 ? '0' : '') + n; };
  var st = { backups: [], labels: {}, ivMin: 0, keep: 5, running: false };

  function fmtDur(sec) { sec = Math.max(0, Math.floor(sec)); var d = Math.floor(sec / 86400); sec %= 86400; return d + 'd:' + pad(Math.floor(sec / 3600)) + 'h:' + pad(Math.floor(sec % 3600 / 60)) + 'm:' + pad(sec % 60) + 's'; }
  function parseDur(t) {
    t = String(t || '').trim().toLowerCase(); if (!t) return null; if (t === '0') return 0;
    var re = /(\d+)\s*([dhms])/g, m, sum = 0, used = '', mult = { d: 86400, h: 3600, m: 60, s: 1 };
    while ((m = re.exec(t))) { if (used.indexOf(m[2]) >= 0) return null; used += m[2]; sum += parseInt(m[1], 10) * mult[m[2]]; }
    if (t.replace(re, '').replace(/[\s:]/g, '') !== '') return null;
    return used ? sum : null;
  }
  function fmtSize(b) { return b >= 1073741824 ? (b / 1073741824).toFixed(1) + ' GB' : b >= 1048576 ? (b / 1048576).toFixed(1) + ' MB' : Math.max(1, Math.round(b / 1024)) + ' KB'; }
  function when(ms) {
    var d = new Date(ms), now = new Date();
    var day = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
    var hm = pad(d.getHours()) + ':' + pad(d.getMinutes());
    if (ms >= day) return 'Today ' + hm;
    if (ms >= day - 86400000) return 'Yesterday ' + hm;
    return d.toLocaleDateString(undefined, { day: 'numeric', month: 'short', year: d.getFullYear() === now.getFullYear() ? undefined : 'numeric' }) + ' ' + hm;
  }
  function ago(ms) {
    var s = (Date.now() - ms) / 1000;
    if (s < 60) return 'just now';
    if (s < 3600) return Math.round(s / 60) + ' min ago';
    if (s < 86400) { var h = Math.round(s / 3600); return h + (h === 1 ? ' hour ago' : ' hours ago'); }
    var dd = Math.round(s / 86400); return dd + (dd === 1 ? ' day ago' : ' days ago');
  }
  function inMs(ms) {
    var s = Math.max(0, Math.round(ms / 1000)), d = Math.floor(s / 86400), h = Math.floor(s % 86400 / 3600), m = Math.floor(s % 3600 / 60);
    return d ? d + 'd ' + h + 'h' : h ? h + 'h ' + m + 'm' : m + 'm';
  }
  function bTime(b) { return Date.parse(b.created_at || b.modified_at) || 0; }

  function tagFor(name) {
    var l = st.labels[name];
    if (!l) return st.ivMin > 0 ? ['Automatic', 'a'] : null;
    if (/^Before (update|installing)/.test(l)) return [l, 'u'];
    if (/^Before restore/.test(l)) return [l, 'r'];
    return [l, ''];
  }

  function render() {
    var list = $('bkList'); list.textContent = '';
    var bs = st.backups.slice().sort(function (a, b) { return bTime(b) - bTime(a); });
    var total = bs.reduce(function (s, b) { return s + (b.size || 0); }, 0);
    $('bkSum').textContent = (bs.length ? bs.length + (bs.length === 1 ? ' backup · ' : ' backups · ') + fmtSize(total) + ' · ' : 'No backups yet · ') + 'world folder only (mods and configs come back from the modpack)';
    if (!bs.length) {
      var e = document.createElement('div'); e.className = 'empty';
      e.textContent = 'Make your first backup with "Back up now", or set a time above to back up automatically.';
      list.appendChild(e);
    }
    bs.forEach(function (b) {
      var t = bTime(b), tg = tagFor(b.name);
      var row = document.createElement('div'); row.className = 'it';
      var icd = document.createElement('span'); icd.className = 'ic'; icd.innerHTML = ic('box', 20);
      var info = document.createElement('div'); info.style.minWidth = '0';
      var nm = document.createElement('div'); nm.className = 'nm';
      var title = document.createElement('span'); title.textContent = t ? when(t) : b.name; nm.appendChild(title);
      if (tg) { var tag = document.createElement('span'); tag.className = 'tag ' + tg[1]; tag.textContent = tg[0]; nm.appendChild(tag); }
      var sub = document.createElement('div'); sub.className = 'mut';
      sub.textContent = fmtSize(b.size || 0) + (t ? ' · ' + ago(t) : '') + ' · ' + b.name;
      info.appendChild(nm); info.appendChild(sub);
      var ac = document.createElement('div'); ac.className = 'ac';
      var dl = document.createElement('a'); dl.className = 'ib'; dl.title = 'Download'; dl.setAttribute('aria-label', 'Download ' + b.name);
      dl.href = '/servers/' + encodeURIComponent(serverId) + '/download/' + encodeURIComponent('backups/' + b.name); dl.setAttribute('download', b.name); dl.innerHTML = ic('dl');
      var rs = document.createElement('button'); rs.type = 'button'; rs.className = 'ib g'; rs.textContent = 'Restore';
      rs.onclick = function () { restore(b, t); };
      var del = document.createElement('button'); del.type = 'button'; del.className = 'ib r'; del.title = 'Delete'; del.setAttribute('aria-label', 'Delete ' + b.name); del.innerHTML = ic('trash');
      del.onclick = function () { remove(b, t); };
      ac.appendChild(dl); ac.appendChild(rs); ac.appendChild(del);
      row.appendChild(icd); row.appendChild(info); row.appendChild(ac);
      list.appendChild(row);
    });
    status();
  }

  function status() {
    var s = $('bkStat'); if (s.dataset.busy) return;
    s.className = 'mut';
    if (!(st.ivMin > 0)) { s.textContent = 'Automatic backups are off · saves by itself'; return; }
    var newest = st.backups.reduce(function (m, b) { return Math.max(m, bTime(b)); }, 0);
    var next = newest ? newest + st.ivMin * 60000 : 0;
    s.textContent = (next && next > Date.now() ? 'Next backup in about ' + inMs(next - Date.now()) : 'Next backup soon') + ' · saves by itself';
  }

  async function labelsGet() {
    try {
      var r = await fetch('/__msm/api/backups/' + encodeURIComponent(serverId) + '/labels', { headers: { Authorization: 'Bearer ' + tok() } });
      if (r.ok) st.labels = (await r.json()).labels || {};
    } catch (e) {}
  }
  function labelSet(name, label) {
    if (!name) return Promise.resolve();
    st.labels[name] = label;
    return fetch('/__msm/api/backups/' + encodeURIComponent(serverId) + '/labels', {
      method: 'POST', headers: { Authorization: 'Bearer ' + tok(), 'Content-Type': 'application/json' },
      body: JSON.stringify({ name: name, label: label })
    }).catch(function () {});
  }
  async function serverRunning() {
    try { var r = await apiFetch('/servers/' + serverId); if (r.ok) { var d = await r.json(); return d.status === 'Running'; } } catch (e) {}
    return false;
  }

  async function loadAll() {
    try {
      var rs = await Promise.all([apiFetch('/servers/' + serverId + '/backups'), labelsGet()]);
      if (rs[0].ok) st.backups = ((await rs[0].json()).backups || []).filter(function (b) { return !b.is_dir; });
      render();
    } catch (e) { console.error('Failed to load backups:', e); }
  }
  async function loadCfg() {
    try {
      var r = await apiFetch('/servers/' + serverId + '/backup/config');
      if (!r.ok) return;
      var d = await r.json();
      st.ivMin = d.interval_minutes || 0; st.keep = d.retention_count || 5;
      $('bkIv').value = fmtDur(st.ivMin * 60); $('bkKeep').value = st.keep;
      status(); render();
    } catch (e) {}
  }

  // ---- settings auto-save
  var saveT = null;
  function onSet() {
    var iv = parseDur($('bkIv').value), k = parseInt($('bkKeep').value, 10), s = $('bkStat');
    var badIv = iv === null || (iv > 0 && iv < 60) || iv > 365 * 86400, badK = !(k >= 1 && k <= 50);
    $('bkIv').classList.toggle('bad', badIv); $('bkKeep').classList.toggle('bad', badK);
    clearTimeout(saveT);
    s.dataset.busy = '1';
    if (badIv || badK) { s.className = 'bad'; s.textContent = badIv ? 'Use a time like 1d:00h:00m:00s (at least 1 minute), or 0 for off' : 'Keep 1 to 50 backups'; return; }
    s.className = 'mut'; s.textContent = 'Saving…';
    saveT = setTimeout(async function () {
      var mins = Math.round(iv / 60);
      try {
        var r = await apiFetch('/servers/' + serverId + '/backup/config', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ interval_minutes: mins > 0 ? mins : null, retention_count: k }) });
        delete s.dataset.busy;
        if (r.ok) { st.ivMin = mins; st.keep = k; render(); s.className = 'ok'; s.textContent = 'Saved' + (mins > 0 ? ' · ' + s.textContent.replace(/ · saves by itself$/, '') : ' · automatic backups off'); }
        else { s.className = 'bad'; s.textContent = "Couldn't save (HTTP " + r.status + ')'; }
      } catch (e) { delete s.dataset.busy; s.className = 'bad'; s.textContent = "Couldn't save"; }
    }, 800);
  }
  $('bkIv').addEventListener('input', onSet);
  $('bkKeep').addEventListener('input', onSet);
  $('bkIv').addEventListener('blur', function () { var v = parseDur(this.value); if (v !== null) this.value = fmtDur(Math.round(v / 60) * 60); });

  // ---- actions
  async function makeBackup(label) {
    if (await serverRunning()) {
      try { await apiFetch('/servers/' + serverId + '/cmd', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ cmd: 'save-all flush' }) }); } catch (e) {}
      await new Promise(function (r) { setTimeout(r, 3000); });
    }
    var r = await apiFetch('/servers/' + serverId + '/backup', { method: 'POST' });
    var d = {}; try { d = await r.json(); } catch (e) {}
    if (!r.ok) throw new Error(d.error || 'HTTP ' + r.status);
    await labelSet(d.backup, label);
    return d.backup;
  }

  $('bkNow').addEventListener('click', async function () {
    var b = this, lbl = b.querySelector('span');
    b.disabled = true; lbl.textContent = 'Backing up…';
    try { await makeBackup('Manual'); toast('Backup made'); await loadAll(); }
    catch (e) { toast("Couldn't make a backup: " + e.message, 'error'); }
    finally { b.disabled = false; lbl.textContent = 'Back up now'; }
  });

  async function restore(b, t) {
    var running = await serverRunning();
    var ok = await window.msmConfirm({
      title: 'Restore the ' + (t ? when(t) : b.name) + ' backup?',
      message: 'The world is replaced with this backup. Your current world is backed up first, so you can go back.' + (running ? ' The server stops, restores, and starts again.' : ''),
      confirmText: 'Restore', danger: true
    });
    if (!ok) return;
    try {
      toast('Backing up the current world…');
      await makeBackup('Before restore');
      if (running) {
        toast('Stopping the server…');
        await apiFetch('/servers/' + serverId + '/stop', { method: 'POST' });
        for (var i = 0; i < 40 && await serverRunning(); i++) await new Promise(function (r) { setTimeout(r, 3000); });
      }
      var r = await apiFetch('/servers/' + serverId + '/restore/' + encodeURIComponent(b.name), { method: 'POST' });
      if (!r.ok) { var d = {}; try { d = await r.json(); } catch (e) {} throw new Error(d.error || 'HTTP ' + r.status); }
      if (running) await apiFetch('/servers/' + serverId + '/start', { method: 'POST' });
      toast('Restored' + (running ? ' · server starting' : ''));
    } catch (e) { toast("Couldn't restore: " + e.message, 'error'); }
    loadAll();
  }

  async function remove(b, t) {
    var ok = await window.msmConfirm({ title: 'Delete the ' + (t ? when(t) : b.name) + ' backup?', message: b.name + ' (' + fmtSize(b.size || 0) + ') is deleted for good.', confirmText: 'Delete', danger: true });
    if (!ok) return;
    try {
      var r = await apiFetch('/servers/' + serverId + '/backup/' + encodeURIComponent(b.name), { method: 'DELETE' });
      if (!r.ok) { var d = {}; try { d = await r.json(); } catch (e) {} throw new Error(d.error || 'HTTP ' + r.status); }
      toast('Backup deleted');
    } catch (e) { toast("Couldn't delete: " + e.message, 'error'); }
    loadAll();
  }

  // panel calls these by name
  // load this tab's data only once the tab is actually opened (saves memory and a download per page view)
  function whenOpen(fn) {
    return function () {
      var self = this, args = arguments;
      if (sec.classList.contains('active')) { if (whenOpen.q) whenOpen.q = whenOpen.q.filter(function (x) { return x[0] !== fn; }); return fn.apply(self, args); }
      if (!whenOpen.mo) {
        whenOpen.q = [];
        whenOpen.mo = new MutationObserver(function () {
          if (!sec.classList.contains('active')) return;
          var q = whenOpen.q; whenOpen.q = []; q.forEach(function (x) { x[0].apply(x[1], x[2]); });
        });
        whenOpen.mo.observe(sec, { attributes: true, attributeFilter: ['class'] });
      }
      whenOpen.q = whenOpen.q.filter(function (x) { return x[0] !== fn; });
      whenOpen.q.push([fn, self, args]);
      return Promise.resolve();
    };
  }
  window.loadBackups = whenOpen(loadAll);
  window.loadBackupConfig = whenOpen(loadCfg);
  window.createBackup = function () { $('bkNow').click(); };
  window.saveBackupConfig = onSet;
  window.restoreBackup = function (a, b) { var n = typeof a === 'string' ? a : b; var x = st.backups.filter(function (y) { return y.name === n; })[0]; if (x) restore(x, bTime(x)); };
  window.deleteBackup = function (a, b) { var n = typeof a === 'string' ? a : b; var x = st.backups.filter(function (y) { return y.name === n; })[0]; if (x) remove(x, bTime(x)); };

  setInterval(function () { if (sec.offsetParent) status(); }, 30000);
  // the panel's start-up code calls this for us; load here only if that already happened
  if (document.readyState !== 'loading') { window.loadBackupConfig(); window.loadBackups(); }
})();
