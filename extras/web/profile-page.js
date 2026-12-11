/* mc-web-manager UI add-on: cleaner Settings → Profile pane.
 * Account line (username · role), picture change / switch to a letter avatar,
 * display-name hint, and a password form with repeat field, show/hide, strength
 * bar (min 10 chars) and inline messages instead of alert(). Text only, never HTML.
 */
(function () {
  'use strict';
  var pane = document.getElementById('pane-profile');
  if (!pane || typeof window.apiFetch !== 'function') return;
  var oldWrap = pane.firstElementChild;
  if (!oldWrap) return;
  var MIN = 10;

  var css = document.createElement('style');
  css.textContent = [
    '#msmProf{max-width:640px;font-size:.9rem}',
    '#msmProf .card{background:var(--bg-card);border:1px solid var(--border);border-radius:10px;padding:1.25rem 1.4rem;margin-bottom:1rem}',
    '#msmProf h3{margin:0 0 1rem;font-size:1.05rem}',
    '#msmProf .row{display:flex;align-items:center;gap:.75rem;flex-wrap:wrap}',
    '#msmProf .av{width:64px;height:64px;border-radius:50%;object-fit:cover;border:1px solid var(--border);background:var(--bg-dark);flex-shrink:0}',
    '#msmProf .mut{color:var(--text-muted);font-size:.8rem}',
    '#msmProf label.l{display:block;font-size:.8rem;color:var(--text-muted);margin:.9rem 0 .3rem}',
    '#msmProf .in{display:flex;align-items:center;background:var(--bg-dark);border:1px solid var(--border);border-radius:6px;padding:0 .4rem 0 .6rem;height:38px;box-sizing:border-box}',
    '#msmProf .in:focus-within{border-color:var(--accent-green)}#msmProf .in.bad{border-color:var(--accent-red)}',
    '#msmProf .in input{flex:1;min-width:0;background:transparent;border:0;outline:0;color:var(--text);font:inherit}',
    '#msmProf .eye{background:none;border:0;color:var(--text-muted);cursor:pointer;padding:.3rem;display:flex;border-radius:4px}#msmProf .eye:hover{color:var(--text)}',
    '#msmProf .tick{color:var(--accent-green);display:none;padding:0 .3rem}#msmProf .tick.on{display:flex}',
    '#msmProf .g{display:grid;grid-template-columns:1fr 1fr;gap:0 .75rem}@media(max-width:560px){#msmProf .g{grid-template-columns:1fr}}',
    '#msmProf .bar{display:flex;gap:4px;margin-top:.5rem}#msmProf .bar span{flex:1;height:4px;border-radius:2px;background:#383838;transition:background .15s}',
    '#msmProf .bar.s1 span:nth-child(-n+1){background:#f87171}#msmProf .bar.s2 span:nth-child(-n+2){background:#fbbf24}#msmProf .bar.s3 span:nth-child(-n+3){background:#22c55e}#msmProf .bar.s4 span{background:#22c55e}',
    '#msmProf .meta{display:flex;justify-content:space-between;gap:.5rem;margin-top:.3rem;font-size:.75rem;color:var(--text-muted)}',
    '#msmProf .ib{display:inline-flex;align-items:center;height:30px;padding:0 .7rem;background:transparent;border:1px solid var(--border);border-radius:6px;color:var(--text-muted);cursor:pointer;font:inherit;font-size:.8rem}',
    '#msmProf .ib:hover{color:var(--text);border-color:#4a4a4a}',
    '#msmProf .msg{font-size:.8rem;margin-top:.6rem;min-height:1em}#msmProf .msg.ok{color:var(--accent-green)}#msmProf .msg.bad{color:var(--accent-red)}',
    '#msmProf .btn[disabled]{opacity:.5;cursor:default}',
    '#msmProf .ok{color:var(--accent-green)}#msmProf code{font-family:ui-monospace,Menlo,Consolas,monospace;color:var(--text)}'
  ].join('\n');
  document.head.appendChild(css);

  var EYE = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M2 12s3.5-7 10-7s10 7 10 7s-3.5 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/></svg>';
  var TICK = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" aria-hidden="true"><path d="M5 12l5 5L20 7"/></svg>';
  function pw(id, ac, extra) { return '<div class="in"><input type="password" id="' + id + '" autocomplete="' + ac + '"><span class="tick" id="' + id + 'Ok">' + TICK + '</span><button type="button" class="eye" data-for="' + id + '" aria-label="Show password" title="Show">' + EYE + '</button></div>' + (extra || ''); }

  var ui = document.createElement('div');
  ui.id = 'msmProf';
  ui.innerHTML =
    '<div class="card"><h3>Profile</h3>' +
      '<div class="row"><img class="av" id="pfAv" alt="Your picture"><div><div><span id="pfUser" style="font-weight:600"></span> <span class="mut" id="pfRole"></span></div>' +
      '<div class="row" style="gap:.4rem;margin-top:.45rem"><button class="ib" id="pfPick" type="button">Change picture</button><button class="ib" id="pfLetter" type="button" title="Replace the picture with your first letter">Use letter</button><span class="mut">PNG or JPG, up to 5 MB</span></div></div></div>' +
      '<input type="file" id="pfFile" accept="image/png,image/jpeg,image/webp,image/gif" style="display:none">' +
      '<label class="l" for="pfName">Display name</label><div class="in"><input type="text" id="pfName" maxlength="40" placeholder="Shown at the top right instead of your username"></div>' +
      '<button class="btn btn-primary" id="pfSave" type="button" style="margin-top:1rem">Save profile</button><div class="msg" id="pfMsg"></div>' +
    '</div>' +
    '<div class="card"><h3>Change password</h3>' +
      '<label class="l" for="pwOld">Current password</label>' + pw('pwOld', 'current-password') +
      '<div class="g"><div><label class="l" for="pwNew">New password</label>' + pw('pwNew', 'new-password') + '</div>' +
      '<div><label class="l" for="pwRep">Repeat new password</label>' + pw('pwRep', 'new-password') + '</div></div>' +
      '<div class="bar" id="pwBar"><span></span><span></span><span></span><span></span></div>' +
      '<div class="meta"><span id="pwStr">At least ' + MIN + ' characters</span><span id="pwMatch"></span></div>' +
      '<div id="pwCodeWrap" style="display:none;margin-top:.6rem"><label class="l" for="pwCode">Authenticator code</label><div class="in" style="width:150px"><input id="pwCode" inputmode="numeric" autocomplete="one-time-code" maxlength="7" placeholder="123 456" style="letter-spacing:.2em;text-align:center"></div></div>' +
      '<button class="btn btn-primary" id="pwGo" type="button" style="margin-top:1rem" disabled>Change password</button><div class="msg" id="pwMsg"></div>' +
    '</div>' +
    '<div class="card"><h3>Two-factor login</h3>' +
      '<div class="row"><span id="tfState" class="mut">Loading…</span><button class="btn btn-primary" id="tfOn" type="button" style="margin-left:auto;display:none">Turn on</button><button class="ib" id="tfOff" type="button" style="margin-left:auto;display:none">Turn off</button></div>' +
      '<div id="tfSetup" style="display:none;margin-top:1rem">' +
        '<div class="row" style="align-items:flex-start;gap:1.1rem"><div id="tfQr" style="background:#fff;padding:8px;border-radius:8px;line-height:0"></div>' +
        '<div style="flex:1;min-width:220px"><div style="margin-bottom:.4rem">1. Scan this with an authenticator app (Google Authenticator, Microsoft Authenticator, 2FAS, Aegis…).</div>' +
        '<div class="mut" style="margin-bottom:.6rem">Can\'t scan? Enter this key by hand: <code id="tfKey" style="user-select:all;word-break:break-all"></code></div>' +
        '<div style="margin-bottom:.35rem">2. Type the 6-digit code it shows.</div>' +
        '<div class="row" style="gap:.5rem"><div class="in" style="width:150px"><input id="tfCode" inputmode="numeric" autocomplete="one-time-code" maxlength="7" placeholder="123 456" style="letter-spacing:.2em;text-align:center"></div><button class="btn btn-primary" id="tfConfirm" type="button">Confirm</button><button class="ib" id="tfCancel" type="button">Cancel</button></div></div></div>' +
      '</div>' +
      '<div id="tfOffBox" style="display:none;margin-top:.9rem"><div class="row" style="gap:.5rem"><span class="mut">Your password and a current code turn it off:</span><div class="in" style="width:190px"><input type="password" id="tfOffPw" autocomplete="current-password" placeholder="Password"></div><div class="in" style="width:150px"><input id="tfOffCode" inputmode="numeric" autocomplete="one-time-code" maxlength="7" placeholder="123 456" style="letter-spacing:.2em;text-align:center"></div><button class="ib" id="tfOffGo" type="button" style="color:var(--accent-red)">Turn off</button></div></div>' +
      '<div class="msg" id="tfMsg"></div>' +
    '</div>';
  oldWrap.style.display = 'none';
  pane.insertBefore(ui, oldWrap);

  var $ = function (id) { return document.getElementById(id); };
  var me = null;
  function msg(id, text, kind) { var m = $(id); m.className = 'msg' + (kind ? ' ' + kind : ''); m.textContent = text || ''; }

  async function load() {
    try {
      var r = await apiFetch('/settings/profile');
      if (!r.ok) return;
      me = await r.json();
      $('pfUser').textContent = me.username || '';
      $('pfRole').textContent = me.permission_level ? '· ' + me.permission_level.charAt(0).toUpperCase() + me.permission_level.slice(1) : '';
      $('pfName').value = me.display_name || '';
      $('pfAv').src = (me.avatar_url || '/avatars/' + encodeURIComponent(me.username || '')) + '?v=' + Date.now();
    } catch (e) {}
  }
  function refreshBar() { if (typeof window.initUserBar === 'function') try { window.initUserBar(); } catch (e) {} }

  $('pfSave').addEventListener('click', async function () {
    var b = this; b.disabled = true;
    try {
      var r = await apiFetch('/settings/profile', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ display_name: $('pfName').value.trim() }) });
      var d = {}; try { d = await r.json(); } catch (e) {}
      if (r.ok) { msg('pfMsg', 'Profile saved', 'ok'); refreshBar(); } else msg('pfMsg', "Couldn't save: " + (d.error || 'HTTP ' + r.status), 'bad');
    } catch (e) { msg('pfMsg', "Couldn't save", 'bad'); }
    b.disabled = false;
  });

  async function upload(blob, name) {
    if (blob.size > 5 * 1048576) { msg('pfMsg', 'That picture is over 5 MB', 'bad'); return; }
    var fd = new FormData(); fd.append('avatar', blob, name);
    try {
      var r = await apiFetch('/settings/profile/avatar', { method: 'POST', body: fd });
      var d = {}; try { d = await r.json(); } catch (e) {}
      if (r.ok && d.success) { $('pfAv').src = (d.avatar_url || $('pfAv').src.split('?')[0]) + (String(d.avatar_url || '').indexOf('?') > -1 ? '&' : '?') + 'v=' + Date.now(); msg('pfMsg', 'Picture updated', 'ok'); refreshBar(); }
      else msg('pfMsg', "Couldn't upload: " + (d.error || 'HTTP ' + r.status), 'bad');
    } catch (e) { msg('pfMsg', "Couldn't upload", 'bad'); }
  }
  $('pfPick').addEventListener('click', function () { $('pfFile').click(); });
  $('pfFile').addEventListener('change', function () { var f = this.files && this.files[0]; this.value = ''; if (f) upload(f, f.name); });
  $('pfLetter').addEventListener('click', function () {
    var name = ($('pfName').value.trim() || (me && me.username) || '?'), c = document.createElement('canvas');
    c.width = c.height = 256;
    var x = c.getContext && c.getContext('2d');
    if (!x) { msg('pfMsg', "Your browser can't draw the letter picture", 'bad'); return; }
    x.fillStyle = '#1f3a2a'; x.fillRect(0, 0, 256, 256);
    x.fillStyle = '#4ade80'; x.font = '600 128px system-ui, sans-serif'; x.textAlign = 'center'; x.textBaseline = 'middle';
    x.fillText(name.charAt(0).toUpperCase(), 128, 138);
    c.toBlob(function (b) { if (b) upload(b, 'avatar.png'); }, 'image/png');
  });

  // ---- password form
  function score(p) {
    if (!p) return 0;
    var kinds = [/[a-z]/, /[A-Z]/, /\d/, /[^A-Za-z0-9]/].filter(function (r) { return r.test(p); }).length;
    if (p.length < MIN) return 1;
    if (p.length >= 16 || (p.length >= 12 && kinds >= 3)) return 4;
    if (p.length >= 12 || kinds >= 3) return 3;
    return 2;
  }
  function check() {
    var o = $('pwOld').value, n = $('pwNew').value, r = $('pwRep').value, s = score(n);
    $('pwBar').className = 'bar' + (s ? ' s' + s : '');
    $('pwStr').textContent = !n ? 'At least ' + MIN + ' characters' : n.length < MIN ? 'Too short · ' + n.length + ' of ' + MIN + ' characters' : ['', '', 'OK', 'Strong', 'Very strong'][s] + ' · ' + n.length + ' characters';
    $('pwStr').style.color = !n ? '' : s === 1 ? 'var(--accent-red)' : s === 2 ? '#fbbf24' : 'var(--accent-green)';
    var match = n && r && n === r;
    $('pwRepOk').classList.toggle('on', !!match);
    $('pwRep').parentNode.classList.toggle('bad', !!r && !match && r.length >= Math.min(n.length, 1) && r.length >= n.length);
    $('pwMatch').textContent = r && !match ? "Passwords don't match" : '';
    $('pwMatch').style.color = 'var(--accent-red)';
    var same = o && n && o === n;
    if (same) $('pwStr').textContent = 'Pick a password different from the current one';
    $('pwGo').disabled = !(o && n.length >= MIN && match && !same);
  }
  ['pwOld', 'pwNew', 'pwRep'].forEach(function (id) { $(id).addEventListener('input', function () { msg('pwMsg', ''); check(); }); });
  ui.addEventListener('click', function (e) {
    var b = e.target.closest('.eye'); if (!b) return;
    var i = $(b.getAttribute('data-for')), show = i.type === 'password';
    i.type = show ? 'text' : 'password'; b.setAttribute('aria-label', show ? 'Hide password' : 'Show password'); b.title = show ? 'Hide' : 'Show';
    b.style.color = show ? 'var(--accent-green)' : '';
  });
  $('pwRep').addEventListener('keydown', function (e) { if (e.key === 'Enter' && !$('pwGo').disabled) $('pwGo').click(); });
  $('pwGo').addEventListener('click', async function () {
    var b = this; b.disabled = true;
    try {
      var r = await apiFetch('/settings/profile/password', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ old_password: $('pwOld').value, new_password: $('pwNew').value, code: $('pwCode').value.replace(/\D/g, '') }) });
      var d = {}; try { d = await r.json(); } catch (e) {}
      if (r.ok) {
        ['pwOld', 'pwNew', 'pwRep'].forEach(function (id) { $(id).value = ''; $(id).type = 'password'; }); $('pwCode').value = '';
        check(); msg('pwMsg', d.message || 'Password changed. Use the new one next time you sign in.', 'ok');
      } else {
        if (d.need_otp) { $('pwCodeWrap').style.display = ''; $('pwCode').focus(); }
        msg('pwMsg', d.need_otp ? d.error : (r.status === 401 || /incorrect/i.test(d.error || '')) ? 'The current password is wrong' : "Couldn't change it: " + (d.error || 'HTTP ' + r.status), 'bad');
        if (r.status === 401 || /incorrect/i.test(d.error || '')) $('pwOld').focus();
        check();
      }
    } catch (e) { msg('pwMsg', "Couldn't change it", 'bad'); check(); }
  });


  // ---- two-factor login
  function tfFmt(el) { el.addEventListener('input', function () { var d = el.value.replace(/\D/g, '').slice(0, 6); el.value = d.length > 3 ? d.slice(0, 3) + ' ' + d.slice(3) : d; }); }
  tfFmt($('tfCode')); tfFmt($('tfOffCode')); tfFmt($('pwCode'));
  async function tfApi(path, body) {
    var r = await fetch('/settings/profile/2fa' + path, { method: body ? 'POST' : 'GET', headers: { 'Authorization': 'Bearer ' + ((function () { try { return localStorage.getItem('token') || ''; } catch (e) { return ''; } })()), 'Content-Type': 'application/json' }, body: body ? JSON.stringify(body) : undefined });
    var d = {}; try { d = await r.json(); } catch (e) {}
    if (!r.ok) throw new Error(d.error || 'HTTP ' + r.status);
    return d;
  }
  function tfShow(on) {
    var s = $('tfState'); s.className = on ? 'ok' : 'mut';
    s.textContent = on ? 'On · signing in asks for a code from your authenticator app' : 'Off · only your password protects this account';
    $('tfOn').style.display = on ? 'none' : ''; $('tfOff').style.display = on ? '' : 'none';
    $('tfSetup').style.display = 'none'; $('tfOffBox').style.display = 'none';
    // with 2FA on, changing the password also needs a current code
    $('pwCodeWrap').style.display = on ? '' : 'none';
  }
  async function tfLoad() { try { tfShow((await tfApi('')).enabled); } catch (e) { $('tfState').textContent = "Couldn't load: " + e.message; } }
  function loadQrLib() {
    return new Promise(function (res, rej) {
      if (window.qrcode) return res();
      var s = document.createElement('script'); s.src = '/__msm/vendor/qrcode.js'; s.onload = res; s.onerror = function () { rej(new Error('QR library missing')); };
      document.head.appendChild(s);
    });
  }
  $('tfOn').addEventListener('click', async function () {
    msg('tfMsg', '');
    try {
      var d = await tfApi('/setup', {});
      $('tfKey').textContent = d.secret.replace(/(.{4})/g, '$1 ').trim();
      var q = $('tfQr'); q.textContent = '';
      try { await loadQrLib(); var qr = window.qrcode(0, 'M'); qr.addData(d.uri); qr.make(); q.innerHTML = qr.createSvgTag({ cellSize: 4, margin: 0 }); }
      catch (e) { q.style.display = 'none'; }
      $('tfSetup').style.display = ''; $('tfOn').style.display = 'none'; $('tfCode').value = ''; $('tfCode').focus();
    } catch (e) { msg('tfMsg', "Couldn't start: " + e.message, 'bad'); }
  });
  $('tfCancel').addEventListener('click', function () { tfShow(false); });
  async function tfConfirm() {
    try { await tfApi('/enable', { code: $('tfCode').value.replace(/\D/g, '') }); tfShow(true); msg('tfMsg', 'Two-factor login is on. Keep your phone handy when you sign in.', 'ok'); }
    catch (e) { msg('tfMsg', e.message, 'bad'); $('tfCode').focus(); }
  }
  $('tfConfirm').addEventListener('click', tfConfirm);
  $('tfCode').addEventListener('keydown', function (e) { if (e.key === 'Enter') tfConfirm(); });
  $('tfOff').addEventListener('click', function () { $('tfOffBox').style.display = $('tfOffBox').style.display === 'none' ? '' : 'none'; $('tfOffPw').focus(); });
  async function tfOff() {
    try { await tfApi('/disable', { password: $('tfOffPw').value, code: $('tfOffCode').value.replace(/\D/g, '') }); $('tfOffPw').value = ''; $('tfOffCode').value = ''; tfShow(false); msg('tfMsg', 'Two-factor login is off', 'ok'); }
    catch (e) { msg('tfMsg', e.message, 'bad'); }
  }
  $('tfOffGo').addEventListener('click', tfOff);
  $('tfOffCode').addEventListener('keydown', function (e) { if (e.key === 'Enter') tfOff(); });

  window.loadProfile = function () { tfLoad(); return load(); };
  if (document.readyState !== 'loading') window.loadProfile();
})();
