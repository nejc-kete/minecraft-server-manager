/* mc-web-manager UI add-on: server page header.
 * - "⋯" menu next to Start/Stop with Restart, Back up now, Server options… and Delete server…
 * - Server options: stop when nobody plays, recommended Java flags, memory limit;
 *   a warning above the cards when the memory limit is risky for this machine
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
    '.msm-stopped-cards .send-btn{opacity:.45;pointer-events:none}',
    '#msmMemWarn{display:none;gap:.55rem;align-items:flex-start;border:1px solid rgba(251,191,36,.35);background:rgba(251,191,36,.07);color:#fbbf24;border-radius:8px;padding:.65rem .8rem;font-size:.85rem;margin:.75rem 0}',
    '#msmOptBg{position:fixed;inset:0;background:rgba(0,0,0,.55);z-index:1000;display:flex;align-items:center;justify-content:center;padding:16px}',
    '#msmOpt{background:var(--bg-card,#1e1e1e);border:1px solid var(--border);border-radius:12px;width:100%;max-width:460px;padding:1.25rem 1.4rem;font-size:.9rem;box-shadow:0 12px 40px rgba(0,0,0,.5)}',
    '#msmOpt h3{margin:0 0 1rem;font-size:1.1rem}',
    '#msmOpt .row{display:flex;align-items:center;justify-content:space-between;gap:1rem;padding:.75rem 0;border-top:1px solid #2c2c2c}',
    '#msmOpt .sub{display:block;font-size:.76rem;color:var(--text-muted);margin-top:.2rem}',
    '#msmOpt select{background:var(--bg-dark,#121212);border:1px solid var(--border);border-radius:6px;color:var(--text);font:inherit;padding:.4rem .55rem}',
    '#msmOpt .btns{display:flex;justify-content:flex-end;gap:.5rem;margin-top:1rem}',
    '#msmOpt .err{color:var(--accent-red);font-size:.8rem;min-height:1em;margin-top:.5rem}',
    '#msmOpt .warnline{color:#fbbf24}'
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
  var optItem = item('Server options…', openOptions);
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
  if (!isAdmin()) { menu.lastChild.remove(); menu.lastChild.remove(); optItem.remove(); }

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
  // The panel answers this itself. The login is
  // the session cookie; a stored 'cookie' placeholder is never sent as a token.
  function panelFetch(path, opts) {
    var t = ''; try { t = localStorage.getItem('token') || ''; } catch (e) {}
    var h = t && t !== 'cookie' ? { Authorization: 'Bearer ' + t } : {};
    return fetch(path, Object.assign({ credentials: 'same-origin', cache: 'no-store' }, opts || {}, { headers: h }));
  }
  function overview() {
    if (ovP && Date.now() - ovT < 30000) return ovP;
    ovT = Date.now();
    ovP = panelFetch('/servers-overview')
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
      var o = await loadOpts();
      if (o && o.idle_minutes) bits.push('stops after ' + (o.idle_minutes >= 60 ? (o.idle_minutes / 60) + ' h' : o.idle_minutes + ' min') + ' with nobody online');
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

  // ---- server options (admins): stop when empty, Java flags, memory warning
  var opts = null, optsT = 0;
  function optFetch(body) {
    // apiFetch adds the panel's own login (the session cookie when the
    // stored token is only the 'cookie' placeholder)
    var po = { method: body ? 'POST' : 'GET', body: body ? JSON.stringify(body) : undefined,
      headers: body ? { 'Content-Type': 'application/json' } : {} };
    return apiFetch('/servers/' + encodeURIComponent(serverId) + '/options', po);
  }
  function api(path, body) {
    return optFetch(body).then(function (r) {
        return r.json().catch(function () { return {}; }).then(function (d) { if (!r.ok) throw new Error(d.error || 'HTTP ' + r.status); return d; });
      });
  }
  function memRisk(o) {
    if (!o || !o.memory_gb || !o.mem_total_gb) return '';
    var t = o.mem_total_gb, m = o.memory_gb, other = o.other_running_gb || 0;
    if (m > t - 1.5) return 'This server may use up to ' + m + ' GB, and this machine has ' + t + ' GB in total. If it really grows that far, Linux has to stop a program to free memory. About ' + Math.max(2, Math.floor(t - 3)) + ' GB is a safer limit (Config tab).';
    if (m + other > t - 1) return 'Together with the other running servers (' + other + ' GB) this server may use more memory than this machine has (' + t + ' GB). Lower a limit or stop a server.';
    return '';
  }
  var memWarn = document.createElement('div'); memWarn.id = 'msmMemWarn';
  grid.parentNode.insertBefore(memWarn, grid);
  async function loadOpts(force) {
    if (!isAdmin()) return null;
    if (!force && opts && Date.now() - optsT < 60000) return opts;
    try { opts = await api('server-options/' + encodeURIComponent(serverId)); optsT = Date.now(); } catch (e) { return opts; }
    var w = memRisk(opts);
    memWarn.textContent = w; memWarn.style.display = w ? 'flex' : 'none';
    return opts;
  }
  // seconds <-> "1d:00h:00m:00s"
  function fmtDhms(t) {
    t = Math.max(0, Math.floor(t || 0));
    var p = function (n) { return (n < 10 ? '0' : '') + n; };
    return Math.floor(t / 86400) + 'd:' + p(Math.floor(t % 86400 / 3600)) + 'h:' + p(Math.floor(t % 3600 / 60)) + 'm:' + p(t % 60) + 's';
  }
  function parseDhms(v) {
    var m = /^\s*(\d{1,3})d\s*:\s*(\d{1,2})h\s*:\s*(\d{1,2})m\s*:\s*(\d{1,2})s\s*$/i.exec(v || '');
    if (!m || +m[2] > 23 || +m[3] > 59 || +m[4] > 59) return null;
    return +m[1] * 86400 + +m[2] * 3600 + +m[3] * 60 + +m[4];
  }
  async function openOptions() {
    var o = await loadOpts(true) || {};
    var bg = document.createElement('div'); bg.id = 'msmOptBg';
    var jv = o.jvm || {};
    var mins = [[0, 'Off'], [10, '10 minutes'], [15, '15 minutes'], [30, '30 minutes'], [60, '1 hour'], [120, '2 hours'], [240, '4 hours']];
    bg.innerHTML = '<div id="msmOpt" role="dialog" aria-modal="true" aria-labelledby="msmOptT"><h3 id="msmOptT">Server options</h3>' +
      '<div class="row"><span>Stop when nobody is playing<span class="sub">Frees the server\'s memory after this long with nobody online</span></span><select id="msmIdle" aria-label="Stop when nobody is playing">' +
        mins.map(function (x) { return '<option value="' + x[0] + '">' + x[1] + '</option>'; }).join('') + '</select></div>' +
      '<label class="row"><span>Recommended Java settings<span class="sub" id="msmJvSub">Tuned memory settings (Aikar\'s flags) for smoother play. Takes effect at the next start.</span></span><span class="switch"><input type="checkbox" id="msmJv"><span class="slider"></span></span></label>' +
      '<div class="row"><span>Free game files from memory after it stops<span class="sub">A stopped server doesn\'t need its mods and world in memory. 0d:00h:00m:00s frees them right away; a longer time keeps them for a quick restart; <b>never</b> always keeps them. They stay on disk either way.</span></span><input id="msmGc" type="text" spellcheck="false" autocomplete="off" aria-label="Free game files from memory after" placeholder="0d:00h:00m:00s" style="width:10.5em;font-family:ui-monospace,Menlo,Consolas,monospace;text-align:center;padding:.4rem .5rem;background:var(--bg-dark,#171717);border:1px solid var(--border,#383838);border-radius:6px;color:inherit"></div>' +
      '<div class="row"><span>Memory limit<span class="sub" id="msmMemSub"></span></span><span id="msmMemV"></span></div>' +
      '<div class="err" id="msmOptErr"></div>' +
      '<div class="btns"><button type="button" class="btn" id="msmOptCancel">Cancel</button><button type="button" class="btn btn-primary" id="msmOptSave">Save</button></div></div>';
    document.body.appendChild(bg);
    var close = function () { bg.remove(); document.removeEventListener('keydown', esc); };
    var esc = function (e) { if (e.key === 'Escape') close(); };
    document.addEventListener('keydown', esc);
    bg.addEventListener('click', function (e) { if (e.target === bg) close(); });
    $('msmIdle').value = String(o.idle_minutes || 0);
    $('msmGc').value = o.free_game_cache_after === 'never' ? 'never' : fmtDhms(o.free_game_cache_after || 0);
    var jvBox = $('msmJv'); jvBox.checked = !!jv.enabled;
    if (!jv.supported) { jvBox.disabled = true; $('msmJvSub').textContent = "Not available for this server: it isn't started through variables.txt."; }
    else if (jv.conflict) { jvBox.disabled = true; $('msmJvSub').textContent = 'This server already uses another garbage collector (' + jv.conflict + ').'; }
    $('msmMemV').textContent = o.memory_gb ? o.memory_gb + ' GB' : '—';
    var risk = memRisk(o);
    $('msmMemSub').textContent = risk || (o.mem_total_gb ? 'This machine has ' + o.mem_total_gb + ' GB. Change it in the Config tab.' : 'Change it in the Config tab.');
    if (risk) $('msmMemSub').className = 'sub warnline';
    $('msmOptCancel').onclick = close;
    $('msmOptSave').onclick = async function () {
      var b = this; b.disabled = true; $('msmOptErr').textContent = '';
      var gcText = $('msmGc').value.trim().toLowerCase();
      var gc = gcText === 'never' ? 'never' : parseDhms(gcText);
      if (gc === null || (gc !== 'never' && gc > 365 * 86400)) {
        $('msmOptErr').textContent = 'Write it as 0d:00h:00m:00s (up to 365 days), or never.';
        b.disabled = false; $('msmGc').focus(); return;
      }
      var body = { idle_minutes: +$('msmIdle').value, free_game_cache_after: gc };
      if (!jvBox.disabled) body.jvm_flags = jvBox.checked;
      try {
        opts = await api('server-options/' + encodeURIComponent(serverId), body); optsT = Date.now();
        close();
        if (window.msmToast) window.msmToast(body.jvm_flags !== undefined && body.jvm_flags !== !!jv.enabled ? 'Saved · Java settings apply at the next start' : 'Saved');
        refresh();
      } catch (e) { $('msmOptErr').textContent = "Couldn't save: " + e.message; b.disabled = false; }
    };
    $('msmIdle').focus();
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
