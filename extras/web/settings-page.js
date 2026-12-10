/* mc-web-manager UI add-on: cleaner Settings → Servers pane.
 * Panel card: version + "Up to date · checked X ago" + Check now, plain toggles,
 * update checks as a drop-down, and a warning that a panel update restarts it
 * (which stops running Minecraft servers). CurseForge card: masked key status,
 * Test key (msm-updater /__msm/api/cf-test), replace key. Text only, never HTML.
 */
(function () {
  'use strict';
  var pane = document.getElementById('pane-servers');
  if (!pane || typeof window.apiFetch !== 'function') return;
  var oldWrap = pane.firstElementChild;
  if (!oldWrap) return;

  var css = document.createElement('style');
  css.textContent = [
    '#msmSet{max-width:640px;font-size:.9rem}',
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
    '#msmSet .ib{display:inline-flex;align-items:center;gap:.35rem;height:32px;padding:0 .75rem;background:transparent;border:1px solid var(--border);border-radius:6px;color:var(--text-muted);cursor:pointer;font:inherit;font-size:.82rem}',
    '#msmSet .ib:hover{color:var(--text);border-color:#4a4a4a}#msmSet .ib[disabled]{opacity:.5;cursor:default}',
    '#msmSet .warn{display:flex;gap:.5rem;align-items:flex-start;border:1px solid rgba(251,191,36,.35);background:rgba(251,191,36,.07);color:#fbbf24;border-radius:8px;padding:.6rem .75rem;font-size:.8rem;margin-top:.4rem;line-height:1.45}',
    '#msmSet .warn svg{flex-shrink:0;margin-top:.1rem}',
    '#msmSet .saved{font-size:.75rem;min-height:1em;margin-top:.5rem}',
    '#msmSet .cm-sub.off{opacity:.45;pointer-events:none}'
  ].join('\n');
  document.head.appendChild(css);

  var I = {
    check: '<path d="M5 12l5 5L20 7"/>',
    refresh: '<path d="M20 11a8 8 0 1 0-2.3 5.7M20 4v7h-7"/>',
    warn: '<path d="M12 9v4M12 17h.01M10.3 3.9L1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z"/>',
    key: '<path d="M15 7a2 2 0 1 0 0 .01M21 2l-9.6 9.6M15.5 7.5L19 11l2-2-3.5-3.5"/><circle cx="7.5" cy="15.5" r="5.5"/>'
  };
  function ic(n, s) { return '<svg width="' + (s || 15) + '" height="' + (s || 15) + '" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' + I[n] + '</svg>'; }
  function sw(id) { return '<span class="switch"><input type="checkbox" id="' + id + '"><span class="slider"></span></span>'; }

  var ui = document.createElement('div');
  ui.id = 'msmSet';
  ui.innerHTML =
    '<div class="card"><h3>Minepanel</h3>' +
      '<div class="row"><span class="ver" id="stVer">…</span><span id="stState" class="mut">Loading…</span>' +
      '<button class="ib" id="stCheck" type="button" style="margin-left:auto">' + ic('refresh') + 'Check now</button>' +
      '<button class="btn btn-primary" id="stUpdate" type="button" style="display:none">Update to <span id="stLatest"></span></button></div>' +
      '<label class="ln switch-row"><span>Start the panel when the machine boots<span class="sub" id="stBootSub"></span></span>' + sw('stBoot') + '</label>' +
      '<div class="ln"><span>Check for panel updates</span><select id="stEvery" aria-label="How often to check for panel updates">' +
        '<option value="0">Off</option><option value="60">Every hour</option><option value="360">Every 6 hours</option><option value="1440">Every day</option><option value="10080">Every week</option></select></div>' +
      '<label class="ln switch-row"><span>Install panel updates by itself<span class="sub">Restarts the panel when an update arrives</span></span>' + sw('stAuto') + '</label>' +
      '<div class="warn">' + ic('warn', 16) + '<span>Updating restarts the panel, which also stops running Minecraft servers. Update when nobody is playing, then start them again.</span></div>' +
      '<div class="saved mut" id="stSaved"></div>' +
    '</div>' +
    '<div class="card" id="cmCard"><h3>Memory cache</h3>' +
      '<div class="row"><span><span class="ver" id="cmNow">…</span> <span class="mut" id="cmTot"></span></span>' +
      '<button class="ib" id="cmFree" type="button" style="margin-left:auto">' + ic('refresh') + 'Free now</button></div>' +
      '<div class="mut" style="margin-top:.35rem">Linux keeps recently used files in memory to make them faster to open, and gives that memory back as soon as a program needs it. Proxmox still counts it as used. Freeing it only touches the panel\'s own files: servers, backups, the panel program and its update downloads.</div>' +
      '<label class="ln switch-row"><span>Free cached server files automatically</span>' + sw('cmOn') + '</label>' +
      '<div class="ln cm-sub"><span>How often</span><select id="cmEvery" aria-label="How often to free cached server files">' +
        '<option value="0">Only when a server stops</option><option value="1">Every hour</option><option value="3">Every 3 hours</option><option value="6">Every 6 hours</option><option value="12">Every 12 hours</option><option value="24">Every day</option></select></div>' +
      '<label class="ln switch-row cm-sub"><span>After updates, backups and new installs<span class="sub">Panel updates, modpack updates, every new backup, and a newly installed server once it\'s done</span></span>' + sw('cmEvt') + '</label>' +
      '<label class="ln switch-row cm-sub"><span>Right after a server stops<span class="sub">Frees that server\'s files once it has shut down</span></span>' + sw('cmStop') + '</label>' +
      '<label class="ln switch-row cm-sub"><span>Include running servers<span class="sub">Otherwise only their backups are freed. Running servers read their files again afterwards, which can cause a short lag.</span></span>' + sw('cmRun') + '</label>' +
      '<div class="saved mut" id="cmMsg"></div>' +
    '</div>' +
    '<div class="card"><h3>CurseForge API key</h3>' +
      '<div class="row"><span id="stKey" class="mut">Loading…</span><span id="stKeyTest" class="mut"></span>' +
      '<button class="ib" id="stTest" type="button" style="margin-left:auto">' + ic('key') + 'Test key</button></div>' +
      '<div class="row" style="margin-top:.8rem"><input type="password" id="stNewKey" placeholder="Paste a new key to replace it" autocomplete="off" style="flex:1;min-width:200px"><button class="btn btn-primary" id="stSaveKey" type="button">Save</button></div>' +
      '<div class="mut" style="margin-top:.45rem">Get a free key at <a href="https://console.curseforge.com/" target="_blank" rel="noopener noreferrer" style="color:inherit">console.curseforge.com</a></div>' +
      '<div class="saved mut" id="stKeyMsg"></div>' +
    '</div>';
  oldWrap.style.display = 'none';
  pane.insertBefore(ui, oldWrap);

  var $ = function (id) { return document.getElementById(id); };
  var tok = function () { try { return localStorage.getItem('token') || ''; } catch (e) { return ''; } };
  var st = null, loading = false;

  function ago(iso) {
    var t = Date.parse(iso); if (!t) return '';
    var s = (Date.now() - t) / 1000;
    if (s < 60) return 'just now';
    if (s < 3600) return Math.round(s / 60) + ' min ago';
    if (s < 86400) return Math.round(s / 3600) + ' h ago';
    return Math.round(s / 86400) + ' days ago';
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
    var mins = d.auto_check ? (d.update_check_interval_minutes || 0) : 0;
    var sel = $('stEvery'), best = '0', diff = Infinity;
    Array.prototype.forEach.call(sel.options, function (o) { var x = Math.abs(+o.value - mins); if (x < diff) { diff = x; best = o.value; } });
    sel.value = best;
    $('stAuto').checked = !!d.auto_install;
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

  var saveT = null;
  function save() {
    if (loading) return;
    var mins = +$('stEvery').value, msg = $('stSaved');
    clearTimeout(saveT);
    msg.className = 'saved mut'; msg.textContent = 'Saving…';
    saveT = setTimeout(async function () {
      try {
        var r = await apiFetch('/settings/manager/config', { method: 'POST', headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ auto_start: $('stBoot').checked, auto_check: mins > 0, auto_install: $('stAuto').checked, update_check_interval_minutes: mins }) });
        var d = {}; try { d = await r.json(); } catch (e) {}
        if (r.ok && d.success !== false) { msg.className = 'saved ok'; msg.textContent = 'Saved'; }
        else { msg.className = 'saved bad'; msg.textContent = d.auto_start_error ? 'Start on boot was not applied: ' + d.auto_start_error : "Couldn't save: " + (d.error || 'HTTP ' + r.status); }
        load();
      } catch (e) { msg.className = 'saved bad'; msg.textContent = "Couldn't save"; }
    }, 300);
  }
  $('stBoot').addEventListener('change', save);
  $('stEvery').addEventListener('change', save);
  $('stAuto').addEventListener('change', async function () {
    if (this.checked) {
      var ok = await window.msmConfirm({ title: 'Install panel updates by itself?', message: 'The panel restarts by itself when an update arrives, which also stops running Minecraft servers.', confirmText: 'Turn on', danger: true });
      if (!ok) { this.checked = false; return; }
    }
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
    var ok = await window.msmConfirm({ title: 'Update the panel to ' + (st && st.latest_version) + '?', message: 'The panel restarts, which also stops running Minecraft servers. Start them again afterwards.', confirmText: 'Update', danger: true });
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
      var r = await fetch('/__msm/api/cf-test', { method: 'POST', headers: { Authorization: 'Bearer ' + tok() } });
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

  // ---- Memory cache card (msm-updater /__msm/api/cache)
  function mb(b) { b = +b || 0; return b >= 1073741824 ? (b / 1073741824).toFixed(1) + ' GB' : Math.round(b / 1048576) + ' MB'; }
  function agoSec(t) { return t ? ago(new Date(t * 1000).toISOString()) : ''; }
  var cmLoading = false, cmT = null;
  function cmRender(d) {
    cmLoading = true;
    $('cmNow').textContent = mb(d.panel_cached);
    $('cmTot').textContent = 'of panel and server files in memory · ' + mb(d.system_cached) + ' cached in total';
    $('cmOn').checked = !!d.enabled; $('cmEvery').value = String(d.every_hours);
    $('cmStop').checked = !!d.on_stop; $('cmRun').checked = !!d.running; $('cmEvt').checked = d.after_events !== false;
    Array.prototype.forEach.call(document.querySelectorAll('#cmCard .cm-sub'), function (el) { el.classList.toggle('off', !d.enabled); });
    var m = $('cmMsg');
    if (d.last_run) { m.className = 'saved mut'; m.textContent = 'Last freed ' + agoSec(d.last_run) + ' · ' + mb(d.last_freed) + (d.last_reason ? ' (' + d.last_reason + ')' : ''); }
    cmLoading = false;
  }
  async function cmApi(path, body) {
    var o = { headers: { Authorization: 'Bearer ' + tok() } };
    if (body) { o.method = 'POST'; o.headers['Content-Type'] = 'application/json'; o.body = JSON.stringify(body); }
    var r = await fetch('/__msm/api/' + path, o), d = {};
    try { d = await r.json(); } catch (e) {}
    if (!r.ok) throw new Error(d.error || 'HTTP ' + r.status);
    return d;
  }
  async function cmLoad() { try { cmRender(await cmApi('cache')); } catch (e) { $('cmNow').textContent = '—'; $('cmMsg').className = 'saved bad'; $('cmMsg').textContent = "Couldn't load: " + e.message; } }
  function cmSave() {
    if (cmLoading) return;
    Array.prototype.forEach.call(document.querySelectorAll('#cmCard .cm-sub'), function (el) { el.classList.toggle('off', !$('cmOn').checked); });
    var m = $('cmMsg'); m.className = 'saved mut'; m.textContent = 'Saving…';
    clearTimeout(cmT);
    cmT = setTimeout(async function () {
      try {
        cmRender(await cmApi('cache', { enabled: $('cmOn').checked, every_hours: +$('cmEvery').value, on_stop: $('cmStop').checked, running: $('cmRun').checked, after_events: $('cmEvt').checked }));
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

  // the panel calls these by name when the pane opens
  window.loadManagerStatus = function () { cmLoad(); return load(); };
  window.loadApiKey = loadKey;
  if (document.readyState !== 'loading') { load(); loadKey(); cmLoad(); }
})();
