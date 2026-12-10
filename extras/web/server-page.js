/* mc-web-manager UI add-on: server page header.
 * - "⋯" menu next to Start/Stop with Restart, Back up now and Delete server…
 *   (the separate Restart and Delete buttons are hidden)
 * - Short subtitle: modpack name + loader and Minecraft version
 * - While stopped: cards for Last online, Address (copy), Memory, Players (max)
 *   and Last backup instead of empty live stats
 * - While stopped: a notice in the console and a disabled command box
 * Text is only ever inserted as text.
 */
(function () {
  'use strict';
  var actions = document.querySelector('.hero-actions');
  var grid = document.getElementById('uptimeDisplay');
  grid = grid && grid.closest('.stat-box') && grid.closest('.stat-box').parentNode;
  if (!actions || !grid || typeof window.apiFetch !== 'function' || typeof serverId === 'undefined') return;

  var css = document.createElement('style');
  css.textContent = [
    '.hero-actions .hero-restart,#heroDeleteBtn{display:none!important}',
    '.hero-actions{position:relative;align-items:center}',
    '#msmMore{display:inline-flex;align-items:center;justify-content:center;width:38px;height:36px;padding:0;background:transparent;border:1px solid var(--border);border-radius:6px;color:var(--text-muted);cursor:pointer}',
    '#msmMore:hover{color:var(--text);border-color:#4a4a4a}',
    '#msmMoreMenu{position:absolute;top:calc(100% + 6px);z-index:50;background:#262626;border:1px solid var(--border);border-radius:8px;padding:.3rem;min-width:170px;box-shadow:0 8px 24px rgba(0,0,0,.4);display:none}',
    '#msmMoreMenu.open{display:block}',
    '#msmMoreMenu button{display:block;width:100%;text-align:left;background:none;border:0;color:var(--text);font:inherit;font-size:.88rem;padding:.5rem .65rem;border-radius:5px;cursor:pointer}',
    '#msmMoreMenu button:hover{background:rgba(255,255,255,.07)}#msmMoreMenu button.r{color:var(--accent-red)}',
    '#msmMoreMenu hr{border:0;border-top:1px solid var(--border);margin:.25rem 0}',
    '#serverSubtitle.msm-hide{display:none}',
    '#msmSub{color:var(--text-muted);font-size:.9rem;margin-top:.25rem}',
    '.msm-stopped-cards .stat-box.msm-live{display:none!important}',
    '#msmStopCards{display:contents}',
    '.msm-running #msmStopCards{display:none}',
    '#msmStopCards .msm-copy{background:none;border:0;color:var(--text-muted);cursor:pointer;padding:0 .15rem;margin-left:.35rem;vertical-align:middle}',
    '#msmStopCards .msm-copy:hover{color:var(--accent-green)}',
    '#msmStopCards .msm-mono{font-family:ui-monospace,Menlo,Consolas,monospace;font-size:.95em}',
    '#msmStopNote{display:none;align-items:center;gap:.45rem;font-size:.78rem;color:var(--text-muted);margin-left:auto}',
    '.msm-stopped-cards #msmStopNote{display:inline-flex}',
    '.terminal-input:disabled{opacity:.55;cursor:not-allowed}',
    '.msm-stopped-cards .send-btn{opacity:.45;pointer-events:none}'
  ].join('\n');
  document.head.appendChild(css);

  var $ = function (id) { return document.getElementById(id); };
  var tok = function () { try { return localStorage.getItem('token') || ''; } catch (e) { return ''; } };
  var page = document.body;

  // ---- ⋯ menu
  var more = document.createElement('button');
  more.id = 'msmMore'; more.type = 'button'; more.title = 'More actions'; more.setAttribute('aria-label', 'More actions');
  more.innerHTML = '<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" aria-hidden="true"><path d="M5 12h.01M12 12h.01M19 12h.01"/></svg>';
  var menu = document.createElement('div'); menu.id = 'msmMoreMenu'; menu.setAttribute('role', 'menu');
  function item(label, fn, cls) {
    var b = document.createElement('button'); b.type = 'button'; b.setAttribute('role', 'menuitem'); b.textContent = label;
    if (cls) b.className = cls;
    b.onclick = function (e) { e.stopPropagation(); menu.classList.remove('open'); fn(); };
    menu.appendChild(b); return b;
  }
  var restartItem = item('Restart', function () { if (typeof window.restartServer === 'function') window.restartServer(); });
  item('Back up now', function () {
    if (typeof window.createBackup === 'function') window.createBackup();
    if (window.msmToast) window.msmToast('Backing up… see the Backup tab');
  });
  menu.appendChild(document.createElement('hr'));
  item('Delete server…', function () { if (typeof window.deleteServer === 'function') window.deleteServer(); }, 'r');
  actions.insertBefore(more, $('heroDeleteBtn') || null);
  actions.appendChild(menu);
  more.addEventListener('click', function (e) {
    e.stopPropagation();
    menu.style.left = more.offsetLeft + 'px';
    menu.classList.toggle('open');
  });
  document.addEventListener('click', function () { menu.classList.remove('open'); });
  document.addEventListener('keydown', function (e) { if (e.key === 'Escape') menu.classList.remove('open'); });
  var isAdmin = function () { try { return localStorage.getItem('permission') === 'admin'; } catch (e) { return false; } };
  if (!isAdmin()) { menu.lastChild.remove(); menu.lastChild.remove(); }

  // ---- subtitle
  var sub0 = $('serverSubtitle');
  var sub = document.createElement('div'); sub.id = 'msmSub';
  if (sub0) { sub0.classList.add('msm-hide'); sub0.parentNode.insertBefore(sub, sub0.nextSibling); }

  // ---- stopped cards
  Array.prototype.forEach.call(grid.querySelectorAll(':scope > .stat-box'), function (b) { b.classList.add('msm-live'); });
  var stopCards = document.createElement('div'); stopCards.id = 'msmStopCards';
  function card(label, id) {
    var b = document.createElement('div'); b.className = 'stat-box';
    var l = document.createElement('span'); l.className = 'stat-box-label'; l.textContent = label;
    var v = document.createElement('span'); v.className = 'stat-box-value'; v.id = id; v.textContent = '—';
    b.appendChild(l); b.appendChild(v); stopCards.appendChild(b); return v;
  }
  var vLast = card('Last online', 'msmLastOnline');
  var vAddr = card('Address', 'msmAddr');
  var vMem = card('Memory', 'msmMem');
  var vPl = card('Players', 'msmPlayers');
  var vBk = card('Last backup', 'msmLastBackup');
  grid.appendChild(stopCards);

  // ---- console notice
  var head = document.querySelector('#section-terminal .terminal-header');
  if (head) {
    head.style.display = 'flex'; head.style.alignItems = 'center';
    var note = document.createElement('span'); note.id = 'msmStopNote';
    note.textContent = 'Server is stopped · showing the last session\'s log';
    head.appendChild(note);
  }
  var input = $('terminalInput');
  var placeholder = input ? input.placeholder : '';

  function ago(ts) {
    if (!ts) return 'Never';
    var s = Date.now() / 1000 - ts;
    if (s < 90) return 'Just now';
    if (s < 3600) return Math.round(s / 60) + ' min ago';
    if (s < 86400) { var h = Math.round(s / 3600); return h + (h === 1 ? ' hour ago' : ' hours ago'); }
    var d = Math.round(s / 86400); return d === 1 ? 'Yesterday' : d + ' days ago';
  }
  function packName(v) {
    v = String(v || '');
    if (/^curseforge-/i.test(v)) return v.replace(/^curseforge-/i, '').replace(/\.zip$/i, '').replace(/\s+-\s+v?(\d)/, ' v$1');
    return v ? 'Minecraft ' + v.replace(/^v/i, '') : '';
  }

  var ovP = null, ovT = 0;
  function overview() {
    if (ovP && Date.now() - ovT < 30000) return ovP;
    ovT = Date.now();
    ovP = fetch('/__msm/api/servers-overview', { headers: { Authorization: 'Bearer ' + tok() } })
      .then(function (r) { return r.ok ? r.json() : {}; }).catch(function () { return {}; });
    return ovP;
  }

  var lastAddr = '';
  async function refresh() {
    try {
      var r = await apiFetch('/servers/' + serverId);
      if (!r.ok) return;
      var s = await r.json();
      var ov = (await overview())[serverId] || {};
      var running = s.status === 'Running' || s.status === 'Starting' || s.status === 'Stopping';
      // subtitle
      var bits = [packName(s.version)];
      if (ov.loader) bits.push(ov.loader + (ov.mc_version ? ' ' + ov.mc_version : ''));
      else if (ov.mc_version) bits.push('Minecraft ' + ov.mc_version);
      sub.textContent = bits.filter(Boolean).join(' · ') || (s.description || '');
      restartItem.style.display = running ? '' : 'none';
      page.classList.toggle('msm-running', running);
      page.classList.toggle('msm-stopped-cards', !running);
      if (input) {
        input.disabled = !running;
        input.placeholder = running ? placeholder : 'Start the server to send commands';
      }
      if (running) return;
      vLast.textContent = ago(ov.last_online);
      lastAddr = location.hostname + ':' + (s.server_port || '25565');
      vAddr.textContent = '';
      var a = document.createElement('span'); a.className = 'msm-mono'; a.textContent = lastAddr; vAddr.appendChild(a);
      var cp = document.createElement('button'); cp.type = 'button'; cp.className = 'msm-copy'; cp.title = 'Copy address'; cp.setAttribute('aria-label', 'Copy address');
      cp.innerHTML = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/></svg>';
      cp.onclick = function () { try { navigator.clipboard.writeText(lastAddr); if (window.msmToast) window.msmToast('Copied ' + lastAddr); } catch (e) {} };
      vAddr.appendChild(cp);
      vMem.textContent = ov.memory_gb ? ov.memory_gb + ' GB' : (s.memory ? String(s.memory).replace(/G$/i, ' GB') : '—');
      vPl.textContent = ov.max_players ? ov.max_players + ' max' : '—';
      vBk.textContent = ov.last_backup ? ago(ov.last_backup) : 'None yet';
    } catch (e) { console.error('server-page add-on:', e); }
  }

  // follow the panel's own 5-second refresh
  var origInfo = window.loadServerInfo;
  if (typeof origInfo === 'function') {
    window.loadServerInfo = function () {
      var p = origInfo.apply(this, arguments);
      Promise.resolve(p).then(refresh);
      return p;
    };
  }
  setTimeout(refresh, 0);
})();
