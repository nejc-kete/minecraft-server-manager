/* mc-web-manager UI add-on (served by nginx, injected into /dashboard).
 * Turns the Servers section into compact full-width rows:
 *   [checkbox] [status dot] name + type | address + copy | live stats | Start/Stop  Open  ⋯
 * plus a bulk action bar (Start, Stop, Restart, Backup, Export, Delete) for selected servers.
 * Reuses the panel's own card markup, live stats (fetchCardStats) and button handlers
 * (handleServerCardAction), so nothing in the panel binary changes.
 */
(function () {
  'use strict';

  // Dashboard System Status: fixed colours — CPU green, memory blue, disk orange (bar + number)
  (function () {
    var s = document.createElement('style');
    s.textContent = '.health-bar.cpu{background:#22c55e!important;box-shadow:0 0 8px rgba(34,197,94,.35)!important}' +
      '.health-bar.memory{background:#3b82f6!important;box-shadow:0 0 8px rgba(59,130,246,.35)!important}' +
      '.health-bar.disk{background:#f97316!important;box-shadow:0 0 8px rgba(249,115,22,.35)!important}' +
      '.health-value.cpu{color:#22c55e!important}.health-value.memory{color:#3b82f6!important}.health-value.disk{color:#f97316!important}';
    document.head.appendChild(s);
  })();

  if (typeof window.buildServerCard !== 'function') return;

  var CSS = [
    '#serversGrid.servers-grid{display:flex;flex-direction:column;gap:0.5rem}',
    '.server-card-item.msm-row{display:grid;grid-template-columns:minmax(0,2.4fr) 210px minmax(0,2.6fr) 200px;align-items:center;gap:1rem;padding:0.6rem 0.9rem;border-radius:8px;position:relative}',
    '.server-card-item.msm-row:hover{border-color:#4a4a4a}',
    '.server-card-item.msm-row.msm-sel{border-color:rgba(34,197,94,.6);background:#1f2a22}',
    '.msm-row .sc-head{display:contents}',
    '.msm-row .sc-head input[type=checkbox]{margin:0}',
    '.msm-row .msm-left{display:flex;align-items:center;gap:0.75rem;min-width:0}',
    '.msm-row .msm-dot{width:9px;height:9px;border-radius:50%;flex:none;background:#6b6b6b}',
    '.msm-row .msm-dot.running{background:var(--accent-green)}',
    '.msm-row .msm-dot.starting,.msm-row .msm-dot.stopping{background:var(--accent-yellow)}',
    '.msm-row .msm-dot.error,.msm-row .msm-dot.crashed,.msm-row .msm-dot.notinstalled{background:var(--accent-red)}',
    '.msm-row .sc-head-main{min-width:0}',
    '.msm-row .sc-title{flex-wrap:nowrap}',
    '.msm-row .sc-name{font-size:0.95rem;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}',
    '.msm-row .sc-title .server-status{display:none}',
    '.msm-row .sc-sub{margin-top:0.1rem;font-size:0.75rem;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}',
    '.msm-row .msm-addr{display:flex;align-items:center;gap:0.25rem;font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-size:0.8rem;color:#d0d0d0;min-width:0}',
    '.msm-row .msm-addr span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}',
    '.msm-row .msm-ib{background:none;border:none;color:var(--text-muted);cursor:pointer;padding:0.15rem 0.3rem;font-size:0.95rem;line-height:1;border-radius:4px}',
    '.msm-row .msm-ib:hover{color:var(--accent-green);background:var(--bg-hover)}',
    '.msm-row .sc-stats{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:1rem;min-width:0}',
    '.msm-row .sc-actions{justify-content:flex-end}',
    '.msm-row .msm-addr.clash span{color:var(--accent-yellow)}',
    '.msm-row .sc-stat{background:none;border:none;padding:0;text-align:left;min-width:0}',
    '.msm-row .sc-label{font-size:0.62rem}',
    '.msm-row .sc-value{display:block;font-size:0.82rem;margin-top:0.1rem;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}',
    '.msm-row .sc-label{display:block;white-space:nowrap}',
    '.msm-row .sc-bar{width:56px;height:3px;margin-top:0.25rem}',
    '.msm-row .msm-warn{color:var(--accent-yellow)}',
    '.msm-row .sc-actions{flex-wrap:nowrap;gap:0.4rem}',
    '.msm-row .sc-actions .btn{white-space:nowrap}',
    '.msm-row .sc-actions .open-btn{background:rgba(34,197,94,.08);color:var(--accent-green);border:1px solid rgba(34,197,94,.45)}',
    '.msm-row .sc-actions .sc-start,.msm-row .sc-actions .sc-stop{background:var(--accent-green);color:#06260f;border:1px solid transparent}',
    '.msm-row .msm-menu{position:absolute;right:0.6rem;top:calc(100% - 0.4rem);background:#2c2c2c;border:1px solid var(--border);border-radius:6px;padding:0.25rem;display:none;z-index:20;min-width:9rem}',
    '.msm-row .msm-menu.open{display:block}',
    '.msm-row .msm-menu button{display:block;width:100%;text-align:left;background:none;border:none;color:var(--text);padding:0.45rem 0.6rem;border-radius:4px;cursor:pointer;font-size:0.85rem}',
    '.msm-row .msm-menu button:hover{background:var(--border)}',
    '.msm-row .msm-menu button.danger{color:var(--accent-red)}',
    '#msmBulk{display:flex;align-items:center;gap:0.5rem;flex-wrap:wrap;border:1px solid #2c2c2c;background:#1c1c1c;color:var(--text-muted);border-radius:8px;padding:0.5rem 0.75rem;margin-bottom:0.6rem;font-size:0.85rem;min-height:2.4rem}',
    '#msmBulk.on{border-color:rgba(34,197,94,.45);background:#1f2a22;color:var(--text)}',
    '#msmBulk .btn{display:none;padding:0.3rem 0.8rem;font-size:0.8rem}',
    '#msmBulk.on .btn{display:inline-block}',
    '#msmBulk .msm-b-primary{background:var(--accent-green);color:#06260f;border:1px solid transparent}',
    '#msmBulk .msm-b-out{background:rgba(34,197,94,.08);color:var(--accent-green);border:1px solid rgba(34,197,94,.45)}',
    '#msmBulk .msm-b-danger{background:rgba(239,68,68,.08);color:var(--accent-red);border:1px solid rgba(239,68,68,.45)}',
    '#msmBulkMsg{margin-left:auto;font-size:0.8rem}',
    '#deleteSelectedBtn,#exportSelectedBtn,#selectedCount{display:none!important}',
    '@media (max-width:1100px){.server-card-item.msm-row{grid-template-columns:minmax(0,2fr) 190px minmax(0,2fr) 190px}}',
    '@media (max-width:760px){.server-card-item.msm-row{grid-template-columns:minmax(0,1fr) auto}.msm-row .msm-addr,.msm-row .sc-stats{display:none}}'
  ].join('\n');
  var st = document.createElement('style');
  st.id = 'msm-servers-list-css';
  st.textContent = CSS;
  document.head.appendChild(st);

  var COPY_SVG = '<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>';
  var CHECK_SVG = '<svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="20 6 9 17 4 12"/></svg>';
  function el(tag, cls, text) {
    var d = document.createElement(tag);
    if (cls) d.className = cls;
    if (text != null) d.textContent = text;
    return d;
  }
  function isNotInstalled(s) {
    var t = (s.server_type || '').toLowerCase();
    return t === 'curseforge' && !s.launch_target && !s.installed_file_id;
  }
  function subtitle(s) {
    var type = typeof window.getServerTypeLabel === 'function' ? window.getServerTypeLabel(s) : (s.server_type || '');
    var v = String(s.version || '');
    if (/^curseforge-/.test(v)) return type + ' · ' + v.replace(/^curseforge-/, '').replace(/\.zip$/i, '');
    if (!v || v === 'curseforge') return s.curseforge_id ? type + ' · project ' + s.curseforge_id : type;
    return type + ' · ' + v;
  }
  function ago(iso) {
    var t = Date.parse(iso);
    if (!t) return null;
    var m = Math.round((Date.now() - t) / 60000);
    if (m < 60) return m <= 1 ? 'Just now' : m + ' min ago';
    var h = Math.round(m / 60);
    if (h < 24) return h + ' h ago';
    var d = Math.round(h / 24);
    return d === 1 ? 'Yesterday' : d + ' days ago';
  }

  // real memory (variables.txt for modpacks) and last time the server wrote its log, from msm-updater
  var ovP = null, ovT = 0;
  // Panel 0.0.95+ answers this itself; older panels: the helper. The login is
  // the session cookie; a stored 'cookie' placeholder is never sent as a token.
  function panelOrHelper(panelPath, helperPath, opts) {
    var t = ''; try { t = localStorage.getItem('token') || ''; } catch (e) {}
    var h = t && t !== 'cookie' ? { Authorization: 'Bearer ' + t } : {};
    var o = Object.assign({ credentials: 'same-origin', cache: 'no-store' }, opts || {}, { headers: h });
    return fetch(panelPath, o).then(function (r) {
      if (r.status !== 404) return r;
      return fetch(helperPath, Object.assign({}, o, { headers: { Authorization: 'Bearer ' + (t === 'cookie' ? 'cookie' : t) } }));
    });
  }
  function overview() {
    if (ovP && Date.now() - ovT < 30000) return ovP;
    ovT = Date.now();
    var t = ''; try { t = localStorage.getItem('token') || ''; } catch (e) {}
    ovP = panelOrHelper('/servers-overview', '/__msm/api/servers-overview')
      .then(function (r) { return r.ok ? r.json() : {}; }).catch(function () { return {}; });
    return ovP;
  }
  function fillOverview(card, id) {
    overview().then(function (ov) {
      var o = ov && ov[id]; if (!o) return;
      var m = card.querySelector('[data-k="mem"] .sc-value'), l = card.querySelector('[data-k="last"] .sc-value');
      if (m && o.memory_gb) m.textContent = o.memory_gb + ' GB';
      if (l && o.last_online) { var a = ago(new Date(o.last_online * 1000).toISOString()); if (a) l.textContent = a; }
    });
  }
  function stat(label, value, cls, key) {
    var w = el('div', 'sc-stat');
    if (key) w.dataset.k = key;
    w.appendChild(el('span', 'sc-label', label));
    w.appendChild(el('span', 'sc-value' + (cls ? ' ' + cls : ''), value));
    return w;
  }
  function copyText(text, btn) {
    var done = function () { btn.innerHTML = CHECK_SVG; btn.style.color = 'var(--accent-green)'; setTimeout(function () { btn.innerHTML = COPY_SVG; btn.style.color = ''; }, 1200); };
    if (navigator.clipboard && window.isSecureContext) { navigator.clipboard.writeText(text).then(done, function () {}); return; }
    var ta = document.createElement('textarea'); ta.value = text; document.body.appendChild(ta); ta.select();
    try { document.execCommand('copy'); done(); } catch (e) {} ta.remove();
  }

  function toRow(card, s) {
    card.classList.add('msm-row');
    var status = isNotInstalled(s) ? 'notinstalled' : String(s.status || '').toLowerCase();
    var running = s.status === 'Running';

    // left: checkbox + dot + name/sub
    var head = card.querySelector('.sc-head');
    var cb = head && head.querySelector('.server-select-checkbox');
    var main = head && head.querySelector('.sc-head-main');
    var sub = main && main.querySelector('.sc-sub');
    if (sub) sub.textContent = subtitle(s);
    var left = el('div', 'msm-left');
    if (cb) {
      left.appendChild(cb);
      cb.addEventListener('change', function () { card.classList.toggle('msm-sel', cb.checked); });
    }
    var dot = el('span', 'msm-dot ' + status);
    dot.title = status === 'notinstalled' ? 'Not installed' : (s.status || '');
    left.appendChild(dot);
    if (main) left.appendChild(main);
    if (head) head.replaceWith(left);

    // address
    var addr = el('div', 'msm-addr');
    var a = location.hostname + ':' + (s.server_port || '25565');
    addr.appendChild(el('span', '', a));
    var cp = el('button', 'msm-ib');
    cp.innerHTML = COPY_SVG;
    cp.type = 'button';
    cp.title = 'Copy address';
    cp.setAttribute('aria-label', 'Copy address ' + a);
    cp.addEventListener('click', function (e) { e.stopPropagation(); copyText(a, cp); });
    addr.appendChild(cp);
    var clash = (window._serversList || []).filter(function (o) { return o.id !== s.id && String(o.server_port || '25565') === String(s.server_port || '25565'); });
    if (clash.length) { addr.classList.add('clash'); addr.title = 'Same port as ' + clash.map(function (o) { return o.name || o.id; }).join(', ') + ' · only one can run at a time. Change it in Config.'; }
    left.insertAdjacentElement('afterend', addr);

    // stats: keep the panel's live ones when running; otherwise show useful facts
    var stats = card.querySelector('.sc-stats');
    if (stats && !running) {
      stats.innerHTML = '';
      if (status === 'notinstalled') {
        stats.appendChild(stat('Status', 'Not installed — modpack never downloaded', 'msm-warn'));
      } else {
        stats.appendChild(stat('Status', s.status || 'Stopped'));
        stats.appendChild(stat('Memory', String(s.memory || '—').replace(/G$/i, ' GB'), '', 'mem'));
        var last = s.started_at ? ago(s.started_at) : null;
        stats.appendChild(stat('Last online', last || 'Never', '', 'last'));
        fillOverview(card, s.id);
      }
    }

    // actions: [Start|Stop] [Open] [⋯ Restart, Delete]
    var acts = card.querySelector('.sc-actions');
    if (acts) {
      var open = acts.querySelector('.open-btn');
      var start = acts.querySelector('.sc-start');
      var stop = acts.querySelector('.sc-stop');
      var restart = acts.querySelector('.sc-restart');
      var del = acts.querySelector('.sc-delete');
      if (open) open.textContent = 'Open';
      if (start && status === 'notinstalled') { start.remove(); start = null; }
      var menu = el('div', 'msm-menu');
      if (restart) { restart.className = 'sc-restart'; restart.textContent = 'Restart'; menu.appendChild(restart); }
      if (del) { del.className = 'sc-delete danger'; del.style.marginLeft = ''; del.textContent = 'Delete…'; menu.appendChild(del); }
      acts.innerHTML = '';
      if (start) acts.appendChild(start);
      if (stop) acts.appendChild(stop);
      if (open) acts.appendChild(open);
      if (menu.children.length) {
        var more = el('button', 'msm-ib', '⋯');
        more.type = 'button';
        more.title = 'More actions';
        more.setAttribute('aria-label', 'More actions for ' + (s.name || s.id));
        more.addEventListener('click', function (e) {
          e.stopPropagation();
          var wasOpen = menu.classList.contains('open');
          document.querySelectorAll('.msm-menu.open').forEach(function (m) { m.classList.remove('open'); });
          if (!wasOpen) menu.classList.add('open');
        });
        acts.appendChild(more);
        card.appendChild(menu);
      }
    }
    return card;
  }

  var origBuild = window.buildServerCard;
  window.buildServerCard = function (s) {
    var card = origBuild.apply(this, arguments);
    try { toRow(card, s); } catch (e) { console.error('servers-list add-on:', e); }
    return card;
  };
  document.addEventListener('click', function () {
    document.querySelectorAll('.msm-menu.open').forEach(function (m) { m.classList.remove('open'); });
  });

  // ---- Bulk action bar ----
  function selectedIds() {
    return Array.prototype.map.call(document.querySelectorAll('.server-select-checkbox:checked'), function (c) { return c.dataset.id; });
  }
  function nameOf(id) {
    var s = (window._serversList || []).filter(function (x) { return x.id === id; })[0];
    return s ? s.name : id;
  }
  function buildBar() {
    var grid = document.getElementById('serversGrid');
    if (!grid || document.getElementById('msmBulk')) return;
    var bar = el('div', '');
    bar.id = 'msmBulk';
    var cnt = el('span', '', 'Select servers to act on several at once');
    cnt.id = 'msmBulkCount';
    bar.appendChild(cnt);
    [['Start', 'start', 'msm-b-primary'], ['Stop', 'stop', 'msm-b-out'], ['Restart', 'restart', 'msm-b-out'],
     ['Backup', 'backup', 'msm-b-out'], ['Export', 'export', 'msm-b-out'], ['Delete…', 'delete', 'msm-b-danger']].forEach(function (b) {
      var btn = el('button', 'btn btn-sm ' + b[2], b[0]);
      btn.type = 'button';
      btn.dataset.act = b[1];
      btn.addEventListener('click', function () { runBulk(b[1], btn); });
      bar.appendChild(btn);
    });
    var msg = el('span', '');
    msg.id = 'msmBulkMsg';
    bar.appendChild(msg);
    grid.insertAdjacentElement('beforebegin', bar);
  }
  function setMsg(text, color) {
    var m = document.getElementById('msmBulkMsg');
    if (m) { m.textContent = text; m.style.color = color || 'var(--text-muted)'; }
  }
  var PAST = { start: 'Started', stop: 'Stopped', restart: 'Restarted', backup: 'Backed up' };
  async function runBulk(act, btn) {
    var ids = selectedIds();
    if (!ids.length) return;
    if (act === 'export') { if (typeof window.exportServers === 'function') window.exportServers(); return; }
    if (act === 'delete') {
      var names = ids.map(nameOf).join(', ');
      var confirmed;
      if (typeof window.msmConfirm === 'function') {
        confirmed = await window.msmConfirm({
          title: 'Delete ' + ids.length + (ids.length === 1 ? ' server' : ' servers'),
          message: 'This permanently deletes **' + names + '** and all their files, including worlds. This can\'t be undone.',
          requireText: 'delete',
          confirmText: 'Delete ' + ids.length + (ids.length === 1 ? ' server' : ' servers')
        });
      } else {
        confirmed = window.prompt('Delete ' + ids.length + ' server(s): ' + names + '\nType delete to confirm.') === 'delete';
      }
      if (!confirmed) { setMsg(''); return; }
      setMsg('Deleting…');
      try {
        var r = await window.apiFetch('/servers/batch-delete', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ ids: ids }) });
        var d = await r.json().catch(function () { return {}; });
        if (r.ok && d.success !== false) setMsg('Deleted ' + ((d.deleted && d.deleted.length) || ids.length) + ' server(s).', 'var(--accent-green)');
        else setMsg('Delete failed: ' + (d.error || ('HTTP ' + r.status)), 'var(--accent-red)');
      } catch (e) { setMsg('Delete failed: ' + e.message, 'var(--accent-red)'); }
      if (typeof window.loadServers === 'function') window.loadServers();
      return;
    }
    var bar = document.getElementById('msmBulk');
    bar.querySelectorAll('.btn').forEach(function (b) { b.disabled = true; });
    var ok = [], failed = [];
    for (var i = 0; i < ids.length; i++) {
      setMsg(btn.textContent + ' ' + (i + 1) + ' of ' + ids.length + '…');
      try {
        var res = await window.apiFetch('/servers/' + encodeURIComponent(ids[i]) + '/' + act, { method: 'POST' });
        var body = await res.json().catch(function () { return {}; });
        if (res.ok && body.success !== false && !body.error) ok.push(ids[i]);
        else failed.push(nameOf(ids[i]) + ' (' + (body.error || body.message || ('HTTP ' + res.status)) + ')');
      } catch (e) { failed.push(nameOf(ids[i]) + ' (' + e.message + ')'); }
    }
    bar.querySelectorAll('.btn').forEach(function (b) { b.disabled = false; });
    var text = (ok.length ? PAST[act] + ' ' + ok.length + '.' : '') + (failed.length ? ' Failed: ' + failed.join(', ') : '');
    setMsg(text.trim(), failed.length ? (ok.length ? 'var(--accent-yellow)' : 'var(--accent-red)') : 'var(--accent-green)');
    if (typeof window.loadServers === 'function') window.loadServers();
  }

  var origSel = window.updateSelectionUI;
  window.updateSelectionUI = function () {
    var r = typeof origSel === 'function' ? origSel.apply(this, arguments) : undefined;
    try {
      buildBar();
      var n = selectedIds().length;
      var bar = document.getElementById('msmBulk');
      var cnt = document.getElementById('msmBulkCount');
      if (bar) bar.classList.toggle('on', n > 0);
      if (cnt) cnt.textContent = n ? n + ' selected' : 'Select servers to act on several at once';
      document.querySelectorAll('.server-select-checkbox').forEach(function (c) {
        var card = c.closest('.server-card-item');
        if (card) card.classList.toggle('msm-sel', c.checked);
      });
    } catch (e) { console.error('servers-list add-on:', e); }
    return r;
  };
  buildBar();
})();
