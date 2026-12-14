/* mc-web-manager UI add-on: cleaner Settings → Servers pane.
 * Panel card: version + "Up to date · checked X ago" + Check now, plain toggles,
 * update checks as a drop-down, safe updates (wait for empty servers, longest
 * wait, waiting status) on panels that support them. CurseForge card: masked key status,
 * Test key (/settings/api-key/test), replace key. Text only, never HTML.
 */
(function () {
  'use strict';
  var pane = document.getElementById('pane-servers');
  if (!pane || typeof window.apiFetch !== 'function') return;
  var oldWrap = pane.firstElementChild;
  if (!oldWrap) return;

  var css = document.createElement('style');
  css.textContent = [
    '#msmSet #acCard{column-span:all;display:block}',
    '#msmSet .card{background:var(--bg-card);border:1px solid var(--border);border-radius:10px;padding:1.25rem 1.4rem;margin-bottom:1rem}',
    '#msmSet h3{margin:0 0 .9rem;font-size:1.05rem}',
    '#msmSet .row{display:flex;align-items:center;gap:.6rem;flex-wrap:wrap}',
    '#msmSet .ver{font-size:1.3rem;font-weight:600}',
    '#msmSet .mut{color:var(--text-muted);font-size:.8rem}',
    '#msmSet .ok{color:var(--accent-green)}#msmSet .bad{color:var(--accent-red)}#msmSet .upd{color:#fbbf24}',
    '#msmSet .ln{display:flex;align-items:center;justify-content:space-between;gap:1rem;padding:.7rem 0;border-top:1px solid #2c2c2c}',
    '#msmSet .ln:first-of-type{margin-top:.9rem}',
    '#msmSet .ln .sub{display:block;font-size:.75rem;color:var(--text-muted);margin-top:.15rem}',
    '#msmSet .ln .sub.bad{color:var(--accent-red)}',
    '#msmSet select,#msmSet input[type=password],#msmSet input[type=text]{background:var(--bg-dark);border:1px solid var(--border);border-radius:6px;color:var(--text);font:inherit;padding:.45rem .6rem;outline:0}',
    '#msmSet select:focus,#msmSet input:focus{border-color:var(--accent-green)}',
    '#msmSet select option{background:#222}',
    '#msmSet input.dur{width:10.5rem;text-align:center;font-variant-numeric:tabular-nums}#msmSet input.dur.bad{border-color:var(--accent-red)}',
    '#msmSet .ib{display:inline-flex;align-items:center;gap:.35rem;height:32px;padding:0 .75rem;background:transparent;border:1px solid var(--border);border-radius:6px;color:var(--text-muted);cursor:pointer;font:inherit;font-size:.82rem}',
    '#msmSet .ib:hover{color:var(--text);border-color:#4a4a4a}#msmSet .ib[disabled]{opacity:.5;cursor:default}',
    '#msmSet .warn{display:flex;gap:.5rem;align-items:flex-start;border:1px solid rgba(251,191,36,.35);background:rgba(251,191,36,.07);color:#fbbf24;border-radius:8px;padding:.6rem .75rem;font-size:.8rem;margin-top:.4rem;line-height:1.45}',
    '#msmSet .warn svg{flex-shrink:0;margin-top:.1rem}',
    '#msmSet .saved{font-size:.75rem;min-height:1em;margin-top:.5rem}',
    '#msmSet .cm-sub.off,#msmSet .st-safe.off{opacity:.45;pointer-events:none}',
    '#acList .ac{display:flex;gap:.75rem;align-items:baseline;padding:.45rem 0;border-top:1px solid #2c2c2c;font-size:.82rem}',
    '#acList .ac .t{color:var(--text-muted);white-space:nowrap;min-width:5.5rem}',
    '#acList .ac .w{flex:1;min-width:0;overflow-wrap:anywhere}',
    '#acList .ac .u{color:var(--text-muted);font-size:.75rem;white-space:nowrap}',
    '#acList .ac .f{color:var(--accent-red);font-size:.75rem;margin-left:.35rem}',
    '#acList .ac.warn-row .w{color:var(--accent-red)}'
  ].join('\n');
  document.head.appendChild(css);

  var I = {
    check: '<path d="M5 12l5 5L20 7"/>',
    refresh: '<path d="M20 11a8 8 0 1 0-2.3 5.7M20 4v7h-7"/>',
    warn: '<path d="M12 9v4M12 17h.01M10.3 3.9L1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z"/>',
    key: '<path d="M15 7a2 2 0 1 0 0 .01M21 2l-9.6 9.6M15.5 7.5L19 11l2-2-3.5-3.5"/><circle cx="7.5" cy="15.5" r="5.5"/>'
  };
  function ic(n, s) { return msm.svg(I[n], s || 15); }
  function sw(id) { return '<span class="switch"><input type="checkbox" id="' + id + '"><span class="slider"></span></span>'; }

  var ui = document.createElement('div');
  ui.id = 'msmSet';
  ui.innerHTML =
    '<div class="card"><h3>Minepanel</h3>' +
      '<div class="row"><span class="ver" id="stVer">…</span><span id="stState" class="mut">Loading…</span>' +
      '<button class="ib" id="stCheck" type="button" style="margin-left:auto">' + ic('refresh') + 'Check now</button>' +
      '<button class="btn btn-primary" id="stUpdate" type="button" style="display:none">Update to <span id="stLatest"></span></button></div>' +
      '<label class="ln switch-row"><span>Start the panel when the machine boots<span class="sub" id="stBootSub"></span></span>' + sw('stBoot') + '</label>' +
      '<div class="ln"><span>Check for panel updates every<span class="sub">At least 1 hour · 0d:00h:00m:00s = off</span></span><input type="text" class="dur" id="stEvery" spellcheck="false" autocomplete="off" placeholder="0d:06h:00m:00s" aria-label="How often to check for panel updates"></div>' +
      '<label class="ln switch-row"><span>Install panel updates by itself<span class="sub">Restarts the panel when an update arrives</span></span>' + sw('stAuto') + '</label>' +
      '<label class="ln switch-row st-safe"><span>Wait until nobody is playing<span class="sub">Tells players in chat, waits for everyone to leave, then updates</span></span>' + sw('stSafe') + '</label>' +
      '<div class="ln st-safe st-wait"><span>Longest wait<span class="sub">After this, players get a 5-minute warning and it updates anyway · 0d:00h:00m:00s = as long as it takes</span></span><input type="text" class="dur" id="stWait" spellcheck="false" autocomplete="off" placeholder="1d:00h:00m:00s" aria-label="Longest time an update waits for players to leave"></div>' +
      '<div class="warn" id="stPending" style="display:none">' + ic('warn', 16) + '<span id="stPendingText"></span></div>' +
      '<div class="mut" id="stNote" style="margin-top:.6rem">Updating restarts the panel. Running Minecraft servers are stopped cleanly first (worlds are saved) and started again automatically.</div>' +
      '<div class="saved mut" id="stSaved"></div>' +
    '</div>' +
    '<div class="card"><h3>CurseForge API key</h3>' +
      '<div class="row"><span id="stKey" class="mut">Loading…</span><span id="stKeyTest" class="mut"></span>' +
      '<button class="ib" id="stTest" type="button" style="margin-left:auto">' + ic('key') + 'Test key</button></div>' +
      '<div class="row" style="margin-top:.8rem"><input type="password" id="stNewKey" placeholder="Paste a new key to replace it" autocomplete="off" style="flex:1;min-width:200px"><button class="btn btn-primary" id="stSaveKey" type="button">Save</button></div>' +
      '<div class="mut" style="margin-top:.45rem">Get a free key at <a href="https://console.curseforge.com/" target="_blank" rel="noopener noreferrer" style="color:inherit">console.curseforge.com</a></div>' +
      '<div class="saved mut" id="stKeyMsg"></div>' +
    '</div>' +
    '<div class="card" id="cmCard"><h3>Memory cache</h3>' +
      '<div class="row"><span><span class="ver" id="cmNow">…</span> <span class="mut" id="cmTot"></span></span>' +
      '<button class="ib" id="cmFree" type="button" style="margin-left:auto">' + ic('refresh') + 'Free now</button></div>' +
      '<div class="mut" style="margin-top:.35rem">Linux keeps recently used files in memory to make them faster to open, and gives that memory back as soon as a program needs it. Proxmox still counts it as used. Freeing only touches files that are written once and rarely read again: backups, logs, crash reports and panel update downloads. Mods, libraries, configs and worlds always stay cached, because servers need them to start and run quickly.</div>' +
      '<label class="ln switch-row"><span>Free cached server files automatically</span>' + sw('cmOn') + '</label>' +
      '<div class="ln cm-sub"><span>Free them every<span class="sub">At least 10 minutes · 0d:00h:00m:00s = only when a server stops</span></span><input type="text" class="dur" id="cmEvery" spellcheck="false" autocomplete="off" placeholder="0d:06h:00m:00s" aria-label="How often to free cached server files"></div>' +
      '<label class="ln switch-row cm-sub"><span>After updates, backups and new installs<span class="sub">Panel updates, modpack updates, every new backup, and a newly installed server once it\'s done</span></span>' + sw('cmEvt') + '</label>' +
      '<label class="ln switch-row cm-sub"><span>Right after a server stops<span class="sub">Frees that server\'s backups and logs once it has shut down</span></span>' + sw('cmStop') + '</label>' +
      '<label class="ln switch-row cm-sub" style="display:none"><span>Include running servers<span class="sub">Otherwise only their backups are freed. Running servers read their files again afterwards, which can cause a short lag.</span></span>' + sw('cmRun') + '</label>' +
      '<div class="saved mut" id="cmMsg"></div>' +
    '</div>' +
    '<div class="card" id="luCard" style="display:none"><h3>Linux updates</h3>' +
      '<div class="row"><span id="luState" class="mut">Loading…</span>' +
      '<button class="ib" id="luNow" type="button" style="margin-left:auto">' + ic('refresh') + 'Install now</button></div>' +
      '<label class="ln switch-row"><span>Install updates automatically<span class="sub">Every night: security fixes and Debian updates, including nginx, OpenSSL and Java. Java waits while a Minecraft server is running.</span></span>' + sw('luAuto') + '</label>' +
      '<div class="ln"><span>Restart when an update needs it<span class="sub">For example a new kernel. Only when nobody is playing; servers stop cleanly and start again afterwards.</span></span><select id="luReboot" aria-label="When the machine may restart for updates">' +
        '<option value="off">Never (I restart myself)</option><option value="2">Between 02:00 and 04:00</option><option value="3">Between 03:00 and 05:00</option><option value="4">Between 04:00 and 06:00</option><option value="5">Between 05:00 and 07:00</option></select></div>' +
      '<div class="saved mut" id="luMsg"></div>' +
    '</div>';
  // Activity card (panel 0.0.93+, admins): who changed what, and when
  var act = document.createElement('div');
  act.className = 'card'; act.id = 'acCard'; act.style.display = 'none';
  act.innerHTML = '<div class="row"><h3 style="margin:0">Activity</h3><button class="ib" id="acLess" type="button" style="margin-left:auto;display:none">Show less</button><button class="ib" id="acMore" type="button">Show more</button></div>' +
    '<div class="mut" style="margin:.35rem 0 .6rem">Changes made through the panel, newest first: who did it, when and from which address.</div><div id="acList"></div>';
  ui.appendChild(act);
  oldWrap.style.display = 'none';
  pane.insertBefore(ui, oldWrap);

  var $ = function (id) { return document.getElementById(id); };
  var tok = msm.token;
  var st = null, loading = false;

  function ago(when) { return msm.ago(when); }
  // duration fields: minutes <-> "0d:06h:00m:00s"
  var LIMITS = {
    stEvery: [60, 30 * 1440, 'Check at most once an hour and at least every 30 days, or 0d:00h:00m:00s for off.'],
    stWait: [10, 7 * 1440, 'Wait 10 minutes to 7 days, or 0d:00h:00m:00s for as long as it takes.'],
    cmEvery: [10, 7 * 1440, 'Free them every 10 minutes to 7 days, or 0d:00h:00m:00s for only when a server stops.']
  };
  function setDur(id, minutes) { var f = $(id); f.value = msm.dhms((minutes || 0) * 60); f.classList.remove('bad'); }
  // minutes, or null (and the reason shown in msgId) if the field isn't valid
  function readDur(id, msgId) {
    var f = $(id), sec = msm.parseDhms(f.value), lim = LIMITS[id], m = sec === null ? null : Math.floor(sec / 60);
    var bad = m === null ? 'Write it as 0d:00h:00m:00s. ' + lim[2] : (m !== 0 && (m < lim[0] || m > lim[1])) ? lim[2] : '';
    f.classList.toggle('bad', !!bad);
    if (bad) { var msg = $(msgId); msg.className = 'saved bad'; msg.textContent = bad; f.focus(); return null; }
    f.value = msm.dhms(m * 60);
    return m;
  }
  function render(d) {
    st = d; loading = true;
    $('stVer').textContent = d.current_version || 'unknown';
    var s = $('stState');
    if (d.error) { s.className = 'bad'; s.textContent = d.error; }
    else if (d.update_available) { s.className = 'upd'; s.textContent = 'Version ' + d.latest_version + ' is available'; }
    else { s.className = 'ok'; s.innerHTML = ic('check'); s.appendChild(document.createTextNode(' Up to date')); }
    if (d.last_check_at && !d.error) { var a = document.createElement('span'); a.className = 'mut'; a.textContent = ' · checked ' + ago(d.last_check_at); s.appendChild(a); }
    $('stUpdate').style.display = d.update_available ? '' : 'none';
    $('stLatest').textContent = d.latest_version || '';
    $('stBoot').checked = !!d.auto_start;
    var bs = $('stBootSub');
    if (d.auto_start_error) { bs.className = 'sub bad'; bs.textContent = d.auto_start_error; }
    else if (d.auto_start && d.auto_start_effective === false) { bs.className = 'sub bad'; bs.textContent = "It won't start on boot yet"; }
    else bs.textContent = '';
    setDur('stEvery', d.auto_check ? (d.update_check_interval_minutes || 0) : 0);
    $('stAuto').checked = !!d.auto_install;
    $('stSafe').checked = d.safe_update !== false;
    setDur('stWait', d.update_max_wait_minutes != null ? d.update_max_wait_minutes : (d.update_max_wait_hours != null ? d.update_max_wait_hours : 24) * 60);
    // Panels before safe updates (0.0.92 and older) don't send these fields:
    // hide the switches and keep the old warning, since it is still true there.
    var hasSafe = d.safe_update !== undefined;
    Array.prototype.forEach.call(ui.querySelectorAll('.st-safe'), function (el) { el.style.display = hasSafe ? '' : 'none'; });
    $('stNote').textContent = hasSafe
      ? 'Updating restarts the panel. Running Minecraft servers are stopped cleanly first (worlds are saved) and started again automatically.'
      : 'Updating restarts the panel, which also stops running Minecraft servers. Update when nobody is playing, then start them again.';
    $('stNote').className = hasSafe ? 'mut' : 'upd';
    syncSafe();
    var pend = $('stPending');
    if (d.update_pending && d.auto_install) {
      pend.style.display = '';
      $('stPendingText').textContent = 'Update ' + d.update_pending + ' is waiting' +
        (d.update_wait_reason ? ': ' + d.update_wait_reason : '') +
        (d.update_pending_since ? ' (ready since ' + ago(d.update_pending_since) + ')' : '');
    } else pend.style.display = 'none';
    loading = false;
  }
  async function load() {
    try { var r = await apiFetch('/settings/manager'); if (r.ok) render(await r.json()); else { $('stState').className = 'mut'; $('stState').textContent = r.status === 403 ? 'Only admins can see this' : "Couldn't load (HTTP " + r.status + ')'; } } catch (e) {}
  }
  async function loadKey() {
    try {
      var r = await apiFetch('/settings');
      if (!r.ok) return;
      var d = await r.json(), k = $('stKey');
      k.innerHTML = '';
      if (d.api_key_set) {
        k.className = 'ok'; k.innerHTML = ic('key');
        var m = String(d.api_key_masked || ''), tail = m.indexOf('...') > -1 ? m.split('...').pop() : '';
        k.appendChild(document.createTextNode(' Key saved' + (tail ? ' · ends in …' + tail : '')));
      } else { k.className = 'bad'; k.textContent = 'No key saved. CurseForge modpacks can\'t be installed until you add one.'; }
    } catch (e) {}
  }

  function syncSafe() {
    var on = $('stAuto').checked;
    Array.prototype.forEach.call(ui.querySelectorAll('.st-safe'), function (el) { el.classList.toggle('off', !on); });
    ui.querySelector('.st-wait').classList.toggle('off', !on || !$('stSafe').checked);
  }
  var saveT = null;
  function save() {
    if (loading) return;
    var mins = readDur('stEvery', 'stSaved'); if (mins === null) return;
    var wait = readDur('stWait', 'stSaved'); if (wait === null) return;
    var msg = $('stSaved');
    clearTimeout(saveT);
    msg.className = 'saved mut'; msg.textContent = 'Saving…';
    saveT = setTimeout(async function () {
      try {
        var r = await apiFetch('/settings/manager/config', { method: 'POST', headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ auto_start: $('stBoot').checked, auto_check: mins > 0, auto_install: $('stAuto').checked, update_check_interval_minutes: mins, safe_update: $('stSafe').checked, update_max_wait_minutes: wait }) });
        var d = {}; try { d = await r.json(); } catch (e) {}
        if (r.ok && d.success !== false) { msg.className = 'saved ok'; msg.textContent = 'Saved'; }
        else { msg.className = 'saved bad'; msg.textContent = d.auto_start_error ? 'Start on boot was not applied: ' + d.auto_start_error : "Couldn't save: " + (d.error || 'HTTP ' + r.status); }
        load();
      } catch (e) { msg.className = 'saved bad'; msg.textContent = "Couldn't save"; }
    }, 300);
  }
  $('stBoot').addEventListener('change', save);
  $('stEvery').addEventListener('change', save);
  $('stSafe').addEventListener('change', function () { syncSafe(); save(); });
  $('stWait').addEventListener('change', save);
  $('stAuto').addEventListener('change', async function () {
    if (this.checked) {
      var ok = await window.msmConfirm({ title: 'Install panel updates by itself?', message: 'The panel restarts by itself when an update arrives. Running Minecraft servers are stopped cleanly and started again afterwards.', confirmText: 'Turn on', danger: true });
      if (!ok) { this.checked = false; syncSafe(); return; }
    }
    syncSafe();
    save();
  });
  $('stCheck').addEventListener('click', async function () {
    var b = this; b.disabled = true; $('stState').className = 'mut'; $('stState').textContent = 'Checking…';
    try {
      var r = await apiFetch('/settings/manager/check', { method: 'POST' });
      var d = {}; try { d = await r.json(); } catch (e) {}
      if (r.ok) render(d); else { $('stState').className = 'bad'; $('stState').textContent = d.error || 'Check failed'; }
    } catch (e) { $('stState').className = 'bad'; $('stState').textContent = 'Check failed'; }
    b.disabled = false;
  });
  $('stUpdate').addEventListener('click', async function () {
    var ok = await window.msmConfirm({ title: 'Update the panel to ' + (st && st.latest_version) + '?', message: st && st.safe_update === undefined ? 'The panel restarts, which also stops running Minecraft servers. Start them again afterwards.' : 'The panel restarts now. Running Minecraft servers are stopped cleanly (worlds saved) and started again after the restart. Players online will be disconnected for about a minute.', confirmText: 'Update', danger: true });
    if (!ok) return;
    $('stState').className = 'mut'; $('stState').textContent = 'Downloading and installing…';
    try {
      var r = await apiFetch('/settings/manager/update', { method: 'POST' });
      var d = {}; try { d = await r.json(); } catch (e) {}
      if (r.ok && d.success) { $('stState').className = 'ok'; $('stState').textContent = d.message || 'Installed · the panel is restarting'; }
      else { $('stState').className = 'bad'; $('stState').textContent = d.error || 'Update failed'; }
    } catch (e) { $('stState').className = 'bad'; $('stState').textContent = 'Update failed'; }
  });
  $('stTest').addEventListener('click', async function () {
    var b = this, out = $('stKeyTest'); b.disabled = true; out.className = 'mut'; out.textContent = '· testing…';
    try {
      var r = await fetch('/settings/api-key/test', { method: 'POST', headers: { Authorization: 'Bearer ' + tok() } });
      var d = {}; try { d = await r.json(); } catch (e) {}
      out.className = d.ok ? 'ok' : 'bad'; out.textContent = '· ' + (d.message || d.error || 'HTTP ' + r.status);
    } catch (e) { out.className = 'bad'; out.textContent = "· Couldn't test"; }
    b.disabled = false;
  });
  async function saveKey() {
    var v = $('stNewKey').value.trim(), msg = $('stKeyMsg');
    if (!v) { msg.className = 'saved bad'; msg.textContent = 'Paste a key first'; $('stNewKey').focus(); return; }
    try {
      var r = await apiFetch('/settings/api-key', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ api_key: v }) });
      var d = {}; try { d = await r.json(); } catch (e) {}
      if (!r.ok) throw new Error(d.error || 'HTTP ' + r.status);
      $('stNewKey').value = ''; msg.className = 'saved ok'; msg.textContent = 'Key saved'; $('stKeyTest').textContent = '';
      await loadKey(); $('stTest').click();
    } catch (e) { msg.className = 'saved bad'; msg.textContent = "Couldn't save: " + e.message; }
  }
  $('stSaveKey').addEventListener('click', saveKey);
  $('stNewKey').addEventListener('keydown', function (e) { if (e.key === 'Enter') saveKey(); });
  $('stNewKey').addEventListener('input', function () { $('stKeyMsg').textContent = ''; });

  // ---- Memory cache card (/settings/cache)
  function mb(b) { b = +b || 0; return b >= 1073741824 ? (b / 1073741824).toFixed(1) + ' GB' : Math.round(b / 1048576) + ' MB'; }
  function agoSec(t) { return t ? ago(new Date(t * 1000).toISOString()) : ''; }
  var cmLoading = false, cmT = null;
  function cmRender(d) {
    cmLoading = true;
    $('cmNow').textContent = mb(d.panel_cached);
    $('cmTot').textContent = 'of backups, logs and update files in memory' +
      (d.game_cached != null ? ' · ' + mb(d.game_cached) + ' of server game files kept' : '') +
      ' · ' + mb(d.system_cached) + ' cached in total';
    $('cmOn').checked = !!d.enabled; setDur('cmEvery', d.every_minutes != null ? d.every_minutes : d.every_hours * 60);
    $('cmStop').checked = !!d.on_stop; $('cmRun').checked = !!d.running; $('cmEvt').checked = d.after_events !== false;
    Array.prototype.forEach.call(document.querySelectorAll('#cmCard .cm-sub'), function (el) { el.classList.toggle('off', !d.enabled); });
    var m = $('cmMsg');
    if (d.last_run) { m.className = 'saved mut'; m.textContent = 'Last freed ' + agoSec(d.last_run) + ' · ' + mb(d.last_freed) + (d.last_reason ? ' (' + d.last_reason + ')' : ''); }
    cmLoading = false;
  }
  async function cmApi(path, body) {
    // apiFetch adds the panel's own login (the HttpOnly session cookie when
    // the stored token is only the 'cookie' placeholder) - don't override it
    var po = body ? { method: 'POST', body: JSON.stringify(body), headers: { 'Content-Type': 'application/json' } } : {};
    var r = await apiFetch('/settings/' + path, po), d = {};
    try { d = await r.json(); } catch (e) {}
    if (!r.ok) throw new Error(d.error || 'HTTP ' + r.status);
    return d;
  }
  async function cmLoad() { try { cmRender(await cmApi('cache')); } catch (e) { $('cmNow').textContent = '—'; $('cmMsg').className = 'saved bad'; $('cmMsg').textContent = "Couldn't load: " + e.message; } }
  function cmSave() {
    if (cmLoading) return;
    Array.prototype.forEach.call(document.querySelectorAll('#cmCard .cm-sub'), function (el) { el.classList.toggle('off', !$('cmOn').checked); });
    var every = readDur('cmEvery', 'cmMsg'); if (every === null) return;
    var m = $('cmMsg'); m.className = 'saved mut'; m.textContent = 'Saving…';
    clearTimeout(cmT);
    cmT = setTimeout(async function () {
      try {
        cmRender(await cmApi('cache', { enabled: $('cmOn').checked, every_minutes: every, on_stop: $('cmStop').checked, running: $('cmRun').checked, after_events: $('cmEvt').checked }));
        m.className = 'saved ok'; m.textContent = 'Saved';
      } catch (e) { m.className = 'saved bad'; m.textContent = "Couldn't save: " + e.message; }
    }, 300);
  }
  ['cmOn', 'cmEvery', 'cmEvt', 'cmStop', 'cmRun'].forEach(function (id) { $(id).addEventListener('change', cmSave); });
  $('cmFree').addEventListener('click', async function () {
    var b = this, m = $('cmMsg'); b.disabled = true; m.className = 'saved mut'; m.textContent = 'Freeing…';
    try { var d = await cmApi('cache/clear', { running: $('cmRun').checked }); cmRender(d); m.className = 'saved ok'; m.textContent = 'Freed ' + mb(d.freed); }
    catch (e) { m.className = 'saved bad'; m.textContent = "Couldn't free: " + e.message; }
    b.disabled = false;
  });

  // ---- Linux updates (panel 0.0.95+) ----
  var luLoading = false;
  function luRender(d) {
    var card = $('luCard');
    if (!d || !d.available) { card.style.display = d && d.available === false ? '' : 'none'; if (d && d.available === false) { $('luState').textContent = 'Not set up on this machine. Run the installer\'s install-extras.sh to add it.'; $('luAuto').disabled = true; $('luReboot').disabled = true; $('luNow').style.display = 'none'; } return; }
    card.style.display = '';
    luLoading = true;
    var st = d.status || {}, el = $('luState');
    el.textContent = '';
    var main = document.createElement('span');
    if (d.reboot_required) { main.className = 'upd'; main.textContent = 'Restart needed to finish updates' + (st.reboot_packages && st.reboot_packages.length ? ' (' + st.reboot_packages.join(', ') + ')' : ''); }
    else if (st.pending) { main.className = 'upd'; main.textContent = st.pending + ' update' + (st.pending === 1 ? '' : 's') + ' waiting' + (st.pending_security ? ' (' + st.pending_security + ' security)' : ''); }
    else { main.className = 'ok'; main.innerHTML = ic('check'); main.appendChild(document.createTextNode(' Up to date')); }
    el.appendChild(main);
    var bits = [];
    if (st.kernel) bits.push('kernel ' + st.kernel.split('+')[0]);
    if (st.last_run) bits.push('last automatic run ' + ago(st.last_run.replace(' ', 'T')));
    if (st.checked_at) bits.push('checked ' + ago(new Date(st.checked_at * 1000).toISOString()));
    if (bits.length) { var a = document.createElement('span'); a.className = 'mut'; a.textContent = ' · ' + bits.join(' · '); el.appendChild(a); }
    $('luAuto').checked = !!st.auto;
    $('luReboot').value = d.reboot_mode === 'window' ? String(d.window_start) : 'off';
    if (!$('luReboot').value) $('luReboot').value = 'off';
    luLoading = false;
  }
  async function luApi(body) {
    var o = body ? { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) } : {};
    var r = await apiFetch('/settings/os-updates', o), d = {};
    try { d = await r.json(); } catch (e) {}
    if (r.status === 404) return null;            // panel before 0.0.95
    if (!r.ok) throw new Error(d.error || 'HTTP ' + r.status);
    return d;
  }
  async function luLoad() { try { luRender(await luApi()); } catch (e) { $('luCard').style.display = ''; $('luState').className = 'bad'; $('luState').textContent = "Couldn't load: " + e.message; } }
  async function luSave(body, label) {
    if (luLoading) return;
    var m = $('luMsg'); m.className = 'saved mut'; m.textContent = label || 'Saving…';
    try { luRender(await luApi(body)); m.className = 'saved ok'; m.textContent = body.install_now ? 'Installing in the background. This can take a few minutes.' : 'Saved'; }
    catch (e) { m.className = 'saved bad'; m.textContent = "Couldn't save: " + e.message; luLoad(); }
  }
  $('luAuto').addEventListener('change', function () { luSave({ auto: this.checked }); });
  $('luReboot').addEventListener('change', function () {
    var v = this.value;
    luSave(v === 'off' ? { reboot_mode: 'off' } : { reboot_mode: 'window', window_start: +v });
  });
  $('luNow').addEventListener('click', function () { luSave({ install_now: true }, 'Starting…'); });

  // ---- Activity ----
  var acLimit = 5;
  function acDescribe(e) {
    var p = String(e.path || ''), m = String(e.method || ''), ok = e.status < 400, x;
    var srv = function (id) { return decodeURIComponent(id); };
    if (p === '/login') return ok ? 'Signed in' : 'Failed sign-in (wrong username or password)';
    if (p === '/login/2fa') return 'Failed sign-in (wrong 2FA code)';
    if ((x = p.match(/^\/servers\/([^/]+)\/(start|stop|restart)$/))) return { start: 'Started ', stop: 'Stopped ', restart: 'Restarted ' }[x[2]] + srv(x[1]);
    if ((x = p.match(/^\/servers\/([^/]+)\/cmd$/))) return 'Sent a console command to ' + srv(x[1]);
    if ((x = p.match(/^\/servers\/([^/]+)\/restore\//))) return 'Restored a backup of ' + srv(x[1]);
    if ((x = p.match(/^\/servers\/([^/]+)\/backup\/config$/))) return 'Changed backup settings of ' + srv(x[1]);
    if ((x = p.match(/^\/servers\/([^/]+)\/backup\/.+/)) && m === 'DELETE') return 'Deleted a backup of ' + srv(x[1]);
    if ((x = p.match(/^\/servers\/([^/]+)\/backup$/))) return 'Made a backup of ' + srv(x[1]);
    if ((x = p.match(/^\/servers\/([^/]+)\/update\/config$/))) return 'Changed modpack update settings of ' + srv(x[1]);
    if ((x = p.match(/^\/servers\/([^/]+)\/update\/(perform|install)/))) return 'Updated the modpack of ' + srv(x[1]);
    if ((x = p.match(/^\/servers\/([^/]+)\/players$/))) return 'Changed whitelist or operators of ' + srv(x[1]);
    if ((x = p.match(/^\/servers\/([^/]+)\/(file|upload|mkdir|extract-zip)/))) return (m === 'DELETE' ? 'Deleted a file of ' : 'Changed files of ') + srv(x[1]);
    if (p === '/servers/batch-delete') return 'Deleted servers';
    if (p === '/servers/import') return 'Imported a server';
    if (p === '/servers/export') return 'Exported a server';
    if (p === '/servers') return 'Created a server';
    if ((x = p.match(/^\/servers\/([^/]+)$/)) && m === 'DELETE') return 'Deleted server ' + srv(x[1]);
    if ((x = p.match(/^\/servers\/([^/]+)/))) return 'Changed settings of ' + srv(x[1]);
    if (p === '/settings/manager/update') return 'Updated the panel';
    if (p === '/settings/manager/config') return 'Changed panel update settings';
    if (p === '/settings/profile/password') return 'Changed own password';
    if (p.indexOf('/settings/users') === 0) return 'Changed panel users';
    if (p === '/settings/api-key') return 'Changed the CurseForge key';
    if (p.indexOf('/settings') === 0) return 'Changed panel settings';
    return m + ' ' + p;
  }
  async function acLoad() {
    try {
      var r = await apiFetch('/settings/activity?limit=' + acLimit);
      if (!r.ok) { act.style.display = 'none'; return; }
      var d = await r.json(), list = $('acList'); act.style.display = '';
      list.textContent = '';
      (d.items || []).forEach(function (e) {
        var row = document.createElement('div'); row.className = 'ac'; var p0 = String(e.path || '');
        if (e.status >= 400 && (p0 === '/login' || p0 === '/login/2fa')) row.classList.add('warn-row');
        var t = document.createElement('span'); t.className = 't'; t.textContent = ago(e.at); t.title = new Date(e.at).toLocaleString();
        var w = document.createElement('span'); w.className = 'w'; w.textContent = acDescribe(e);
        if (e.status >= 400 && p0 !== '/login' && p0 !== '/login/2fa') { var f = document.createElement('span'); f.className = 'f'; f.textContent = 'failed'; w.appendChild(f); }
        var u = document.createElement('span'); u.className = 'u'; u.textContent = (e.user || (p0 === '/login' ? '' : 'unknown')) + (e.ip ? ' · ' + e.ip : '');
        row.appendChild(t); row.appendChild(w); row.appendChild(u); list.appendChild(row);
      });
      if (!(d.items || []).length) list.innerHTML = '<div class="mut">Nothing recorded yet.</div>';
      $('acMore').style.display = (d.items || []).length < acLimit ? 'none' : '';
      $('acLess').style.display = acLimit > 5 ? '' : 'none';
    } catch (e) { act.style.display = 'none'; }
  }
  $('acMore').addEventListener('click', function () { acLimit += 20; acLoad(); });
  $('acLess').addEventListener('click', function () { acLimit = 5; acLoad(); });

  // the panel calls these by name when the pane opens
  window.loadManagerStatus = function () { cmLoad(); acLoad(); luLoad(); return load(); };
  window.loadApiKey = loadKey;
  if (document.readyState !== 'loading') { load(); loadKey(); cmLoad(); acLoad(); luLoad(); }
})();
