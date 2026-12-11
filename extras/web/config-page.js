/* mc-web-manager UI add-on: cleaner server Config tab.
 * Flat sections (General, Memory and launch, Network, Game settings, Behaviour).
 * Panel fields still save through the panel's own /servers/<id>/config.
 * Game settings (server.properties) and modpack memory (variables.txt) save
 * through the panel at /servers/<id>/config/properties. All values go in as text, never HTML.
 */
(function () {
  'use strict';
  if (typeof window.loadServerConfig !== 'function' || typeof window.saveServerConfig !== 'function') return;
  var sec = document.getElementById('section-config');
  if (!sec) return;

  var css = document.createElement('style');
  css.textContent = [
    '#msmCfg{font-size:.9rem}',
    '#msmCfg .sh{font-size:.8rem;font-weight:600;color:var(--text-muted);margin:1.4rem 0 .75rem;padding-bottom:.4rem;border-bottom:1px solid var(--border)}',
    '#msmCfg .sh:first-child{margin-top:.25rem}',
    '#msmCfg .g{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:.75rem 1rem}',
    '@media(max-width:900px){#msmCfg .g{grid-template-columns:repeat(2,minmax(0,1fr))}}',
    '@media(max-width:560px){#msmCfg .g{grid-template-columns:minmax(0,1fr)}}',
    '#msmCfg label.l{display:block;font-size:.8rem;color:var(--text-muted);margin-bottom:.3rem}',
    '#msmCfg .in{display:flex;align-items:center;gap:.4rem;background:var(--bg-dark);border:1px solid var(--border);border-radius:6px;padding:0 .6rem;min-height:36px;box-sizing:border-box}',
    '#msmCfg .in:focus-within{border-color:var(--accent-green)}',
    '#msmCfg .in.bad{border-color:var(--accent-red)}',
    '#msmCfg .in input,#msmCfg .in select{flex:1;min-width:0;background:transparent;border:0;outline:0;color:var(--text);font:inherit;padding:.45rem 0}',
    '#msmCfg .in select option{background:#222}',
    '#msmCfg .in.ro{color:var(--text-muted)}',
    '#msmCfg .u{color:var(--text-muted);font-size:.8rem;white-space:nowrap}',
    '#msmCfg .hint{font-size:.72rem;color:var(--text-muted);margin-top:.25rem}',
    '#msmCfg .hint.bad{color:var(--accent-red)}#msmCfg .hint.ok{color:var(--accent-green)}',
    '#msmCfg .pair{display:grid;grid-template-columns:minmax(0,1fr) 92px;gap:.5rem}',
    '#msmCfg .ib{background:none;border:0;color:var(--text-muted);cursor:pointer;padding:.2rem;display:flex}',
    '#msmCfg .ib:hover{color:var(--text)}',
    '#msmCfg .tg{display:grid;grid-template-columns:1fr 1fr;gap:.1rem 2rem}',
    '@media(max-width:700px){#msmCfg .tg{grid-template-columns:1fr}}',
    '#msmCfg .tg .switch-row{display:flex;justify-content:space-between;align-items:center;padding:.45rem 0;margin:0}',
    '#msmCfg .tg .sub{display:block;font-size:.72rem;color:var(--text-muted)}',
    '#msmCfgPill{display:none;font-size:.72rem;font-weight:500;padding:.15rem .55rem;border-radius:999px;background:rgba(251,191,36,.12);color:#fbbf24;margin-left:.6rem;vertical-align:middle}',
    '#msmCfgDiscard{display:none}',
    'body.msm-cfg-dirty #msmCfgPill{display:inline-block}body.msm-cfg-dirty #msmCfgDiscard{display:inline-block}'
  ].join('\n');
  document.head.appendChild(css);

  // header: "Server configuration  [Unsaved changes]   Discard  Save changes"
  var head = sec.querySelector('h3');
  var saveBtn = sec.querySelector('button[onclick^="saveServerConfig"]');
  if (head) {
    head.textContent = 'Server configuration';
    var pill = document.createElement('span'); pill.id = 'msmCfgPill'; pill.textContent = 'Unsaved changes';
    head.appendChild(pill);
  }
  if (saveBtn) {
    saveBtn.textContent = 'Save changes';
    var wrap = document.createElement('div'); wrap.style.cssText = 'display:flex;gap:.5rem';
    var disc = document.createElement('button'); disc.id = 'msmCfgDiscard'; disc.className = 'btn btn-secondary'; disc.type = 'button'; disc.textContent = 'Discard';
    disc.onclick = function () { if (data) render(); };
    saveBtn.parentNode.insertBefore(wrap, saveBtn); wrap.appendChild(disc); wrap.appendChild(saveBtn);
  }

  var token = function () { try { return localStorage.getItem('token') || ''; } catch (e) { return ''; } };
  var isAdmin = function () { try { return localStorage.getItem('permission') === 'admin'; } catch (e) { return false; } };
  function msm(path, opts) {
    opts = opts || {};
    opts.headers = Object.assign({ Authorization: 'Bearer ' + token() }, opts.headers || {});
    return fetch(path, opts);
  }
  function el(tag, attrs, kids) {
    var n = document.createElement(tag);
    if (attrs) for (var k in attrs) {
      if (k === 'text') n.textContent = attrs[k];
      else if (k === 'class') n.className = attrs[k];
      else if (k in n && typeof attrs[k] !== 'string') n[k] = attrs[k];
      else n.setAttribute(k, attrs[k]);
    }
    (kids || []).forEach(function (c) { if (c) n.appendChild(typeof c === 'string' ? document.createTextNode(c) : c); });
    return n;
  }
  function icon(name) { var i = el('span', { 'aria-hidden': 'true' }); i.style.cssText = 'display:inline-flex'; i.innerHTML = ICONS[name]; return i; }
  var ICONS = {
    lock: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>',
    copy: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/></svg>'
  };

  function field(label, input, opts) {
    opts = opts || {};
    var box = el('div', { class: 'in' + (opts.ro ? ' ro' : '') }, [input].concat(opts.after || []));
    var f = el('div', null, [el('label', { class: 'l', text: label }), box]);
    if (opts.hint != null) { var h = el('div', { class: 'hint', text: opts.hint }); if (opts.hintId) h.id = opts.hintId; f.appendChild(h); }
    return f;
  }
  function inp(id, value, type, extra) {
    var i = el('input', Object.assign({ id: id, type: type || 'text' }, extra || {}));
    i.value = value == null ? '' : String(value);
    return i;
  }
  function sel(id, options, value) {
    var s = el('select', { id: id });
    options.forEach(function (o) { var op = el('option', { value: o[0], text: o[1] }); if (String(o[0]) === String(value)) op.selected = true; s.appendChild(op); });
    return s;
  }
  function toggle(id, label, sub, on) {
    var cb = el('input', { type: 'checkbox', id: id }); cb.checked = !!on;
    var left = el('span', null, [label]); if (sub) left.appendChild(el('span', { class: 'sub', text: sub }));
    return el('label', { class: 'switch-row' }, [left, el('span', { class: 'switch' }, [cb, el('span', { class: 'slider' })])]);
  }
  var $ = function (id) { return document.getElementById(id); };

  var data = null; // {s, all, p}
  var initial = '';

  function snapshot() {
    var c = $('msmCfg'); if (!c) return '';
    return Array.prototype.map.call(c.querySelectorAll('input,select'), function (i) { return i.id + '=' + (i.type === 'checkbox' ? i.checked : i.value); }).join('|');
  }
  function markDirty() { document.body.classList.toggle('msm-cfg-dirty', snapshot() !== initial); }

  function render() {
    var s = data.s, p = data.p, props = (p && p.props) || {};
    var admin = isAdmin();
    var box = $('configProps');
    var root = el('div', { id: 'msmCfg' });

    // General
    root.appendChild(el('div', { class: 'sh', text: 'General' }));
    var g1 = el('div', { class: 'g' });
    g1.appendChild(field('Server name', inp('cfg_name', s.name)));
    g1.appendChild(field('Folder', el('span', { text: String(s.directory || '').replace(/^\.\//, '') , style: 'flex:1;padding:.45rem 0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap' }), { ro: true, after: [icon('lock')], hint: 'Set when the server was created' }));
    if (admin) g1.appendChild(field('Java version', sel('cfg_java_override', [['', 'Automatic'], ['8', 'Java 8'], ['11', 'Java 11'], ['17', 'Java 17'], ['21', 'Java 21'], ['25', 'Java 25']], s.java_override || '')));
    g1.appendChild(field('Log file', inp('cfg_log_location', s.log_location)));
    root.appendChild(g1);

    // Memory and launch
    root.appendChild(el('div', { class: 'sh', text: 'Memory and launch' }));
    var g2 = el('div', { class: 'g' });
    var memVal = p && p.pack_memory_gb != null ? p.pack_memory_gb : (parseInt(String(s.memory || '2G'), 10) || 2);
    var m = p && p.machine;
    g2.appendChild(field('Max memory', inp('cfg_memory', memVal, 'number', { min: '1', max: m ? String(Math.floor(m.total_gb)) : '64', step: '1' }), {
      after: [el('span', { class: 'u', text: 'GB' })], hintId: 'msmMemHint',
      hint: m ? 'Machine has ' + m.total_gb + ' GB · ' + m.available_gb + ' GB free' : ''
    }));
    if (admin) g2.appendChild(field('Start command', inp('cfg_execution_command', s.execution_command)));
    var stopPair = el('div', { class: 'pair' }, [
      el('div', { class: 'in' }, [inp('cfg_stop_command', s.stop_command)]),
      el('div', { class: 'in' }, [inp('cfg_shutdown_timeout', s.shutdown_timeout || 60, 'number', { min: '5', max: '600' }), el('span', { class: 'u', text: 's' })])
    ]);
    var stopF = el('div', null, [el('label', { class: 'l', text: 'Stop command and timeout' }), stopPair]);
    g2.appendChild(stopF);
    root.appendChild(g2);

    // Network
    root.appendChild(el('div', { class: 'sh', text: 'Network' }));
    var g3 = el('div', { class: 'g' });
    g3.appendChild(field('Port', inp('cfg_server_port', s.server_port, 'number', { min: '1', max: '65535' }), { hintId: 'msmPortHint', hint: '' }));
    g3.appendChild(field('Bind address', inp('cfg_server_ip', s.server_ip), { hint: '0.0.0.0 = all networks' }));
    var join = el('span', { id: 'msmJoin', style: 'flex:1;padding:.45rem 0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap' });
    var cp = el('button', { class: 'ib', type: 'button', title: 'Copy', 'aria-label': 'Copy join address' }, [icon('copy')]);
    cp.onclick = function () { try { navigator.clipboard.writeText(join.textContent); window.msmToast && window.msmToast('Copied ' + join.textContent); } catch (e) {} };
    g3.appendChild(field('Join address', join, { ro: true, after: [cp] }));
    root.appendChild(g3);

    // Game settings
    if (p && p.has_properties) {
      root.appendChild(el('div', { class: 'sh', text: 'Game settings' }));
      var g4 = el('div', { class: 'g' });
      g4.appendChild(field('Max players', inp('gp_max-players', props['max-players'], 'number', { min: '1', max: '1000' })));
      g4.appendChild(field('Difficulty', sel('gp_difficulty', [['peaceful', 'Peaceful'], ['easy', 'Easy'], ['normal', 'Normal'], ['hard', 'Hard']], props.difficulty)));
      g4.appendChild(field('Game mode', sel('gp_gamemode', [['survival', 'Survival'], ['creative', 'Creative'], ['adventure', 'Adventure'], ['spectator', 'Spectator']], props.gamemode)));
      g4.appendChild(field('View distance', inp('gp_view-distance', props['view-distance'], 'number', { min: '2', max: '32' }), { after: [el('span', { class: 'u', text: 'chunks' })], hint: 'Lower = less CPU' }));
      g4.appendChild(field('Simulation distance', inp('gp_simulation-distance', props['simulation-distance'], 'number', { min: '2', max: '32' }), { after: [el('span', { class: 'u', text: 'chunks' })] }));
      g4.appendChild(field('MOTD', inp('gp_motd', props.motd, 'text', { maxLength: 200 }), { hint: 'Shown in the multiplayer list' }));
      root.appendChild(g4);
    }

    // Behaviour
    root.appendChild(el('div', { class: 'sh', text: 'Behaviour' }));
    var tg = el('div', { class: 'tg' });
    tg.appendChild(toggle('cfg_auto_start', 'Start when machine boots', null, s.auto_start));
    tg.appendChild(toggle('cfg_crash_detection', 'Restart after a crash', null, s.crash_detection));
    if (p && p.has_properties) {
      tg.appendChild(toggle('gp_white-list', 'Whitelist only', 'Only listed players can join', props['white-list'] === 'true'));
      tg.appendChild(toggle('gp_pvp', 'PvP', 'Players can hurt each other', props.pvp !== 'false'));
    }
    root.appendChild(tg);

    box.textContent = '';
    box.appendChild(root);
    root.addEventListener('input', onInput);
    root.addEventListener('change', onInput);
    refreshDerived();
    initial = snapshot();
    markDirty();
  }

  function refreshDerived() {
    var s = data.s;
    var port = ($('cfg_server_port') || {}).value || '';
    var j = $('msmJoin'); if (j) j.textContent = location.hostname + ':' + port;
    var h = $('msmPortHint');
    if (h) {
      var clash = (data.all || []).filter(function (o) { return o.id !== s.id && String(o.server_port) === String(port); });
      var n = parseInt(port, 10);
      if (!(n >= 1 && n <= 65535)) { h.textContent = 'Enter a port from 1 to 65535'; h.className = 'hint bad'; }
      else if (clash.length) { h.textContent = 'Also used by ' + clash.map(function (o) { return o.name || o.id; }).join(', ') + ' · only one can run at a time'; h.className = 'hint bad'; }
      else { h.textContent = 'Free · no other server uses it'; h.className = 'hint ok'; }
      h.parentNode.querySelector('.in').classList.toggle('bad', h.className.indexOf('bad') > -1 && !clash.length);
    }
    var mh = $('msmMemHint'), mi = $('cfg_memory'), m = data.p && data.p.machine;
    if (mh && mi && m) {
      var v = parseFloat(mi.value);
      var bad = !(v >= 1) || v > m.total_gb;
      mi.parentNode.classList.toggle('bad', bad);
      mh.className = 'hint' + (bad ? ' bad' : '');
      mh.textContent = bad ? 'Enter 1 to ' + Math.floor(m.total_gb) + ' GB' : 'Machine has ' + m.total_gb + ' GB · ' + m.available_gb + ' GB free';
    }
  }
  function onInput() { refreshDerived(); markDirty(); }

  window.loadServerConfig = async function () {
    var box = $('configProps');
    try {
      var r = await apiFetch('/servers/' + serverId);
      if (!r.ok) return;
      var s = await r.json();
      var all = [];
      try { var ra = await apiFetch('/servers'); if (ra.ok) all = await ra.json(); } catch (e) {}
      var p = null;
      if (isAdmin()) { try { var rp = await msm('/servers/' + encodeURIComponent(serverId) + '/config/properties'); if (rp.ok) p = await rp.json(); } catch (e) {} }
      data = { s: s, all: Array.isArray(all) ? all : [], p: p };
      render();
    } catch (e) {
      console.error('Failed to load config:', e);
      if (box) box.textContent = 'Could not load the config. Reload the page to try again.';
    }
  };

  window.saveServerConfig = async function () {
    if (!data || !$('msmCfg')) return;
    var s = data.s, admin = isAdmin();
    var mem = parseInt($('cfg_memory').value, 10);
    var m = data.p && data.p.machine;
    if (!(mem >= 1) || (m && mem > m.total_gb)) { window.msmToast('Enter a memory amount from 1 to ' + (m ? Math.floor(m.total_gb) : 64) + ' GB', 'error'); $('cfg_memory').focus(); return; }
    var port = parseInt($('cfg_server_port').value, 10);
    if (!(port >= 1 && port <= 65535)) { window.msmToast('Enter a port from 1 to 65535', 'error'); $('cfg_server_port').focus(); return; }
    var body = {
      name: $('cfg_name').value,
      log_location: $('cfg_log_location').value,
      autostart_delay: s.autostart_delay || 0,
      server_ip: $('cfg_server_ip').value,
      server_port: String(port),
      memory: mem + 'G',
      shutdown_timeout: parseInt($('cfg_shutdown_timeout').value, 10) || 60,
      remove_old_logs: s.remove_old_logs || 0,
      auto_start: $('cfg_auto_start').checked,
      crash_detection: $('cfg_crash_detection').checked,
      auto_update: !!s.auto_update
    };
    if (admin) {
      body.directory = s.directory;
      body.java_override = $('cfg_java_override').value;
      body.execution_command = $('cfg_execution_command').value;
      body.stop_command = $('cfg_stop_command').value;
    }
    var btn = sec.querySelector('button[onclick^="saveServerConfig"]');
    if (btn) btn.disabled = true;
    try {
      var r = await apiFetch('/servers/' + serverId + '/config', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
      if (!r.ok) { var d = {}; try { d = await r.json(); } catch (e) {} window.msmToast("Couldn't save: " + (d.error || 'HTTP ' + r.status), 'error'); return; }
      if (data.p) {
        var props = {};
        Array.prototype.forEach.call($('msmCfg').querySelectorAll('[id^="gp_"]'), function (i) { props[i.id.slice(3)] = i.type === 'checkbox' ? i.checked : i.value; });
        var rp = await msm('/servers/' + encodeURIComponent(serverId) + '/config/properties', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ props: props, memory_gb: data.p.pack_memory_gb != null ? mem : null }) });
        if (!rp.ok) { var e2 = {}; try { e2 = await rp.json(); } catch (e) {} window.msmToast("Server settings saved, but game settings didn't: " + (e2.error || 'HTTP ' + rp.status), 'error'); return; }
      }
      var running = /running/i.test(String(s.status || ''));
      window.msmToast(running ? 'Saved · restart the server to apply' : 'Saved');
      await window.loadServerConfig();
    } catch (e) {
      window.msmToast("Couldn't save: " + e.message, 'error');
    } finally {
      if (btn) btn.disabled = false;
    }
  };

  window.addEventListener('beforeunload', function (e) { if (document.body.classList.contains('msm-cfg-dirty')) { e.preventDefault(); e.returnValue = ''; } });
  // The panel's own loader may already be running (it starts before this script loads);
  // if it draws its old form, put ours back.
  var cp = $('configProps');
  if (cp) new MutationObserver(function () {
    if ($('cfg_name') && !$('msmCfg')) { if (data) render(); else window.loadServerConfig(); }
  }).observe(cp, { childList: true });
  // the panel's start-up code calls this for us; load here only if that already happened
  if (document.readyState !== 'loading' && !$('msmCfg')) window.loadServerConfig();
})();
