/* mc-web-manager UI add-on: modpack auto-update scheduler (served by nginx).
 * Replaces the server page's old "Auto-Update Check Schedule" box with a card that talks to
 * the panel (/servers/<server>/update/schedule): interval as one field
 * (e.g. 1d:00h:00m:00s), a start time of day, notify-or-install, safety options,
 * a live countdown to the next check, and history.
 */
(function () {
  'use strict';
  if (typeof serverId === 'undefined' || !document.getElementById('section-update')) return;
  var SID = serverId;
  var API = '/servers/' + encodeURIComponent(SID) + '/update/schedule';

  var css = document.createElement('style');
  css.textContent = [
    '#msmUpd{margin-top:1.5rem;background:var(--bg-card);border:1px solid var(--border);border-radius:10px;padding:1.1rem 1.25rem;color:var(--text)}',
    '#msmUpd .row{display:flex;align-items:center;justify-content:space-between;gap:.75rem}',
    '#msmUpd h3{margin:0;font-size:1.05rem}',
    '#msmUpd .mut{color:var(--text-muted);font-size:.8rem}',
    '#msmUpd .lab{display:block;font-size:.8rem;color:var(--text-muted);margin-bottom:.4rem}',
    '#msmUpd .two{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:1rem;margin-top:1rem;align-items:start}',
    '@media (max-width:760px){#msmUpd .two{grid-template-columns:1fr}}',
    '#msmUpd .inp{width:100%;max-width:230px;box-sizing:border-box;background:var(--bg-dark);border:1px solid var(--border);border-radius:6px;color:var(--text);font-family:ui-monospace,Menlo,Consolas,monospace;font-size:1rem;padding:.5rem .65rem;outline:none}',
    '#msmUpd .inp:focus{border-color:var(--accent-green)}#msmUpd .inp.bad{border-color:var(--accent-red)}',
    '#msmUpd input[type=time]{color-scheme:dark}',
    '#msmUpd .msg{font-size:.78rem;margin-top:.35rem;color:var(--accent-green)}#msmUpd .msg.err{color:var(--accent-red)}',
    '#msmUpd .sw{width:38px;height:22px;border-radius:11px;background:#383838;position:relative;cursor:pointer;border:none;flex:none}',
    '#msmUpd .sw::after{content:"";position:absolute;top:3px;left:3px;width:16px;height:16px;border-radius:50%;background:#9b9b9b;transition:.15s}',
    '#msmUpd .sw.on{background:var(--accent-green)}#msmUpd .sw.on::after{left:19px;background:#06260f}',
    '#msmUpd .seg{display:flex;border:1px solid var(--border);border-radius:6px;overflow:hidden;max-width:270px}',
    '#msmUpd .seg button{flex:1;background:var(--bg-dark);color:var(--text-muted);border:none;padding:.45rem .5rem;font-size:.8rem;cursor:pointer}',
    '#msmUpd .seg button.on{background:rgba(34,197,94,.14);color:var(--accent-green)}',
    '#msmUpd .chk{display:flex;gap:.5rem;align-items:flex-start;margin-top:.5rem;cursor:pointer;font-size:.88rem}',
    '#msmUpd .chk input{accent-color:var(--accent-green);margin-top:.2rem}',
    '#msmUpd select.sm{background:var(--bg-dark);color:var(--text);border:1px solid var(--border);border-radius:5px;padding:.15rem .3rem;font-size:.8rem}',
    '#msmUpd .sep{border-top:1px solid #2c2c2c;margin:1rem 0}',
    '#msmUpd .hist>div{display:flex;gap:.6rem;padding:.4rem 0;border-bottom:1px solid #2c2c2c;font-size:.8rem}',
    '#msmUpd .hist>div:last-child{border:none}',
    '#msmUpd .dot{width:8px;height:8px;border-radius:50%;margin-top:.3rem;flex:none;background:#6b6b6b}',
    '#msmUpd .dot.ok{background:var(--accent-green)}#msmUpd .dot.update{background:#67e8f9}#msmUpd .dot.skip{background:var(--accent-yellow)}#msmUpd .dot.error{background:var(--accent-red)}',
    '#msmUpd .next{background:#1f2a22;border:1px solid rgba(34,197,94,.4);border-radius:8px;padding:.45rem .7rem;display:flex;flex-direction:column;gap:.15rem}',
    '#msmUpd .next.off{background:#1c1c1c;border-color:#2c2c2c}',
    '#msmUpd .cnt{font-family:ui-monospace,Menlo,Consolas,monospace;font-size:1.1rem;color:var(--accent-green);white-space:nowrap}',
    '#msmUpd .next.off .cnt{color:var(--text-muted)}',
    '#msmUpd .b{border-radius:6px;padding:.45rem .9rem;font-size:.85rem;font-weight:600;cursor:pointer;border:1px solid transparent}',
    '#msmUpd .bp{background:var(--accent-green);color:#06260f}#msmUpd .bo{background:rgba(34,197,94,.08);color:var(--accent-green);border-color:rgba(34,197,94,.45)}',
    '#msmUpd .b:disabled{opacity:.5;cursor:not-allowed}',
    '#msmUpd .dim{opacity:.45;pointer-events:none}',
    '#msmUpd .busy{color:var(--accent-yellow);font-size:.8rem;margin-top:.5rem}',
    '#msmUpd{margin-top:0;margin-bottom:1rem}',
    '#msmUpd.closed #muMore{display:none}',
    '#msmUpd .opts{display:grid;grid-template-columns:max-content max-content;gap:.15rem 2.5rem;transition:opacity .15s}',
    '#msmUpd .opts.dim{opacity:.35;pointer-events:none}',
    '#msmUpd .lab .note{font-size:.72rem;color:var(--text-muted);margin-left:.5rem}',
    '#msmUpd .times{font-size:.8rem;margin-top:.4rem;color:var(--text)}',
    '#msmUpd .times b{color:var(--accent-green);font-weight:600}',
    '#msmUpd .x{background:#2c2c2c;color:var(--text-muted);border-radius:999px;padding:0 .45rem;font-size:.7rem;margin-right:.35rem}',
    '@media (max-width:640px){#msmUpd .opts{grid-template-columns:1fr}}',
    '#msmUpd .opts .chk{margin-top:.3rem;font-size:.82rem;line-height:1.35}',
    '#msmUpd .opts .chk .mut{font-size:.72rem}'
  ].join('\n');
  document.head.appendChild(css);

  function token() { try { return localStorage.getItem('token') || ''; } catch (e) { return ''; } }
  function api(method, path, body) {
    return fetch(API + (path || ''), {
      method: method, headers: Object.assign({ 'Authorization': 'Bearer ' + token() }, body ? { 'Content-Type': 'application/json' } : {}),
      body: body ? JSON.stringify(body) : undefined
    }).then(function (r) { return r.json().catch(function () { return {}; }).then(function (j) { if (!r.ok) throw new Error(j.error || ('HTTP ' + r.status)); return j; }); });
  }
  function pad(n) { return String(n).padStart(2, '0'); }
  function fmtDur(s) { s = Math.max(0, Math.floor(s)); var d = Math.floor(s / 86400); s %= 86400; return d + 'd:' + pad(Math.floor(s / 3600)) + 'h:' + pad(Math.floor(s % 3600 / 60)) + 'm:' + pad(s % 60) + 's'; }
  function parseDur(t) {
    t = String(t || '').trim().toLowerCase(); if (!t) return null;
    var re = /(\d+)\s*([dhms])/g, m, sum = 0, used = '', mult = { d: 86400, h: 3600, m: 60, s: 1 };
    while ((m = re.exec(t))) { if (used.indexOf(m[2]) >= 0) return null; used += m[2]; sum += parseInt(m[1], 10) * mult[m[2]]; }
    if (t.replace(re, '').replace(/[\s:]/g, '') !== '') return null;
    return used ? sum : null;
  }
  function el(tag, cls, text) { var e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; }
  function when(t) { var d = new Date(t * 1000); return d.toLocaleDateString(undefined, { weekday: 'short' }) + ' ' + pad(d.getHours()) + ':' + pad(d.getMinutes()); }

  // ---- build card (replaces the old minutes-only box) ----
  var oldInput = document.getElementById('updateCheckInterval');
  var oldBox = oldInput ? oldInput.closest('div[style*="margin-top:1.5rem"]') : null;
  var card = el('div'); card.id = 'msmUpd';
  card.innerHTML =
    '<div class="row"><div><h3>Automatic modpack updates</h3><div class="mut" id="muSub">Loading…</div></div>' +
    '<button class="sw" id="muOn" type="button" aria-label="Turn automatic updates on or off"></button></div>' +
    '<div id="muMore"><div id="muBody">' +
    '<div class="two"><div><label class="lab" for="muIv">Check for updates every</label>' +
    '<input class="inp" id="muIv" spellcheck="false" autocomplete="off" placeholder="1d:00h:00m:00s"><div class="msg" id="muIvMsg"></div></div>' +
    '<div><label class="lab" for="muStart">Starting at (your time)</label>' +
    '<input class="inp" type="time" id="muStart" style="max-width:150px"><div class="times" id="muTimes"></div></div>' +
    '<div><span class="lab">Next update check</span><div class="next" id="muNext"><div class="cnt" id="muCnt">--</div><div class="mut" id="muWhen"></div></div></div></div>' +
    '<div style="margin-top:1rem"><span class="lab">When an update is found</span><div class="seg" id="muMode"><button type="button" data-m="notify">Just notify</button><button type="button" data-m="install">Install it</button></div></div>' +
    '<div class="sep"></div><span class="lab">Before installing<span class="note" id="muDimNote" style="display:none">\u2014 not used when \u201cJust notify\u201d is selected</span></span><div class="opts" id="muOpts">' +
    '<label class="chk"><input type="checkbox" id="muBackup"><span>Back up the server first<div class="mut">Keeps the number set in Backups.</div></span></label>' +
    '<label class="chk"><input type="checkbox" id="muSkip"><span>Skip if players are online<div class="mut">Tries again next time.</div></span></label>' +
    '<label class="chk"><input type="checkbox" id="muWarn"><span>Warn players <select class="sm" id="muWarnMin"><option value="1">1 min</option><option value="5">5 min</option><option value="10">10 min</option></select> before</span></label>' +
    '<label class="chk"><input type="checkbox" id="muRestart"><span>Start it again afterwards<div class="mut">Only if it was running.</div></span></label>' +
    '</div></div>' +
    '<div class="sep"></div><span class="lab">History</span><div class="hist" id="muHist"></div>' +
    '<div class="busy" id="muBusy"></div>' +
    '<div style="display:flex;gap:.5rem;justify-content:flex-end;margin-top:.9rem"><span class="mut" id="muSaved" style="align-self:center;margin-right:auto"></span>' +
    '<button class="b bo" id="muNow" type="button" title="Only checks; installing happens on the schedule">Check now</button><button class="b bp" id="muSave" type="button">Save schedule</button></div></div>';
  if (oldBox) oldBox.style.display = 'none'; // hidden, not removed: the panel's own code still writes to it
  var ulist = document.getElementById('updateList');
  if (ulist) ulist.parentNode.insertBefore(card, ulist); else document.getElementById('section-update').appendChild(card);
  var $ = function (id) { return document.getElementById(id); };

  var data = null, offset = 0, mode = 'install', enabled = false, pollT = null;

  var MYTZ = (function () { try { return Intl.DateTimeFormat().resolvedOptions().timeZone || ''; } catch (e) { return ''; } })();
  function subText() {
    var sub = $('muSub'), saved = data && data.config;
    if (data && data.running) { sub.textContent = 'Working on it\u2026'; return; }
    if (!enabled) { sub.textContent = 'Off'; return; }
    if (!saved || !saved.enabled) { sub.textContent = 'On \u00b7 not saved yet'; return; }
    sub.textContent = 'On \u00b7 ' + (saved.mode === 'install' ? 'installs updates' : 'notifies only') +
      (MYTZ && saved.tz !== MYTZ ? ' \u00b7 start time uses ' + (saved.tz || 'server') + ' time \u2014 press Save to use yours' : '');
  }
  function setEnabled(v) { enabled = v; $('muOn').classList.toggle('on', v); card.classList.toggle('closed', !v); subText(); tick(); }
  function setMode(m) {
    mode = m; card.querySelectorAll('#muMode button').forEach(function (b) { b.classList.toggle('on', b.dataset.m === m); });
    $('muOpts').classList.toggle('dim', m === 'notify'); $('muDimNote').style.display = m === 'notify' ? '' : 'none';
  }
  function showTimes() {
    var iv = parseDur($('muIv').value), st = $('muStart').value, el = $('muTimes');
    el.innerHTML = '';
    if (!iv || iv < 60 || !/^\d{2}:\d{2}$/.test(st)) return;
    function b(t) { var x = document.createElement('b'); x.textContent = t; return x; }
    function txt(t) { el.appendChild(document.createTextNode(t)); }
    if (iv % 86400 === 0) { txt(iv === 86400 ? 'Checks daily at ' : 'Checks every ' + (iv / 86400) + ' days at '); el.appendChild(b(st)); return; }
    var parts = st.split(':'), start = (+parts[0]) * 3600 + (+parts[1]) * 60;
    if (86400 % iv === 0 && 86400 / iv <= 8) {
      var list = [];
      for (var t = start; t < start + 86400; t += iv) { var x = t % 86400; list.push(pad(Math.floor(x / 3600)) + ':' + pad(Math.floor(x % 3600 / 60))); }
      list.sort(); txt('Checks at ');
      list.forEach(function (v, i) { if (i) txt(', '); el.appendChild(b(v)); });
      return;
    }
    txt('First at '); el.appendChild(b(st)); txt(', then every ' + fmtDur(iv));
  }
  function ivCheck() {
    var v = parseDur($('muIv').value), msg = $('muIvMsg');
    if (v === null || v < 60) { $('muIv').classList.add('bad'); msg.className = 'msg err'; msg.textContent = v === null ? 'Use a format like 1d:00h:00m:00s, 12h or 90m.' : 'The timer must be at least 1 minute.'; showTimes(); return null; }
    $('muIv').classList.remove('bad'); msg.className = 'msg'; msg.textContent = '= every ' + fmtDur(v); showTimes(); return v;
  }

  function render(d) {
    data = d; offset = d.now * 1000 - Date.now();
    var c = d.config;
    subText();
    if (!render.loaded) {
      render.loaded = true;
      $('muIv').value = fmtDur(c.interval); $('muStart').value = c.start;
      $('muBackup').checked = c.backup; $('muWarn').checked = c.warn; $('muWarnMin').value = String(c.warn_minutes);
      $('muSkip').checked = c.skip_if_players; $('muRestart').checked = c.restart_after;
      setMode(c.mode); setEnabled(c.enabled); ivCheck();
    }
    $('muStart').title = MYTZ ? 'Your time zone: ' + MYTZ : '';
    var h = $('muHist'); h.innerHTML = '';
    if (!d.history.length) h.appendChild(el('div', 'mut', 'Nothing yet.'));
    var groups = [];
    d.history.forEach(function (x) {
      var g = groups[groups.length - 1];
      if (g && g.kind === x.kind && g.text === x.text) g.n++; else groups.push({ kind: x.kind, text: x.text, t: x.t, n: 1 });
    });
    groups.slice(0, 8).forEach(function (x) {
      var r = el('div'); r.appendChild(el('span', 'dot ' + x.kind));
      var t = el('span'); t.style.flex = '1';
      if (x.n > 1) t.appendChild(el('span', 'x', x.n + '\u00d7'));
      t.appendChild(document.createTextNode(x.text)); r.appendChild(t);
      r.appendChild(el('span', 'mut', (x.n > 1 ? 'last ' : '') + when(x.t))); h.appendChild(r);
    });
    $('muBusy').textContent = d.running ? (d.status || 'Working…') : '';
    $('muNow').disabled = d.running;
    clearTimeout(pollT); pollT = setTimeout(load, d.running ? 3000 : 30000);
    tick();
  }
  function tick() {
    if (!data) return;
    var nx = $('muNext'), saved = data.config.enabled && data.next_run;
    nx.classList.toggle('off', !saved);
    if (!saved) { $('muCnt').textContent = '--'; $('muWhen').textContent = data.config.enabled ? 'Save to schedule' : 'Automatic updates are off'; return; }
    var left = data.next_run - (Date.now() + offset) / 1000;
    $('muCnt').textContent = fmtDur(left);
    var t = new Date(data.next_run * 1000);
    $('muWhen').textContent = t.toLocaleDateString(undefined, { weekday: 'long', day: 'numeric', month: 'short' }) + ' at ' + pad(t.getHours()) + ':' + pad(t.getMinutes()) + ':' + pad(t.getSeconds());
    if (left < -15) { load(); }
  }
  function load() { api('GET').then(render).catch(function (e) { $('muSub').textContent = 'Couldn’t load: ' + e.message; }); }

  $('muOn').addEventListener('click', function () {
    setEnabled(!enabled);
    if (enabled) { $('muSaved').textContent = 'Not saved yet'; return; }
    save(true);
  });
  card.querySelectorAll('#muMode button').forEach(function (b) { b.addEventListener('click', function () { setMode(b.dataset.m); $('muSaved').textContent = 'Not saved yet'; }); });
  $('muIv').addEventListener('input', ivCheck);
  $('muIv').addEventListener('blur', function () { var v = ivCheck(); if (v) $('muIv').value = fmtDur(v); });
  $('muStart').addEventListener('input', showTimes);
  ['muStart', 'muBackup', 'muWarn', 'muWarnMin', 'muSkip', 'muRestart'].forEach(function (id) { $(id).addEventListener('change', function () { $('muSaved').textContent = 'Not saved yet'; }); });
  function save(turningOff) {
    var iv = ivCheck();
    if (!iv) { if (turningOff) iv = data ? data.config.interval : 86400; else { $('muIv').focus(); return; } }
    if (!/^\d{2}:\d{2}$/.test($('muStart').value)) { if (turningOff) $('muStart').value = data ? data.config.start : '04:00'; else { $('muSaved').textContent = 'Pick a start time'; return; } }
    $('muSave').disabled = true;
    api('POST', '', { enabled: enabled, interval: iv, start: $('muStart').value, mode: mode, backup: $('muBackup').checked, warn: $('muWarn').checked,
      warn_minutes: parseInt($('muWarnMin').value, 10), skip_if_players: $('muSkip').checked, restart_after: $('muRestart').checked, tz: MYTZ })
      .then(function (d) { render(d); $('muSaved').textContent = 'Saved'; if (window.msmToast) window.msmToast(turningOff ? 'Automatic updates turned off' : 'Update schedule saved'); })
      .catch(function (e) { $('muSaved').textContent = 'Couldn’t save: ' + e.message; })
      .then(function () { $('muSave').disabled = false; });
  }
  $('muSave').addEventListener('click', function () { save(false); });
  $('muNow').addEventListener('click', function () {
    $('muNow').disabled = true;
    api('POST', '/run').then(render).catch(function (e) { $('muBusy').textContent = e.message; $('muNow').disabled = false; });
  });
  setInterval(tick, 1000);
  // first read is shared with version-install.js (same endpoint)
  window.__msmSchedFirst = api('GET');
  window.__msmSchedFirst.then(render).catch(function (e) { $('muSub').textContent = 'Couldn’t load: ' + e.message; });
})();
