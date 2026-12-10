/* mc-web-manager UI add-on: cleaner Settings → Users pane.
 * User rows with avatar letter, You / System tags; the msm-updater service account
 * is locked (no delete / role / password here) because auto-updates, backup labels,
 * log cleanup and the extra tabs depend on it. Add-user form with role cards and a
 * 10-character password minimum; inline password reset; styled delete confirm.
 * Names are only inserted as text.
 */
(function () {
  'use strict';
  var pane = document.getElementById('pane-users');
  if (!pane || typeof window.apiFetch !== 'function') return;
  var oldWrap = pane.firstElementChild;
  if (!oldWrap) return;
  var MIN = 10, NAME = /^[A-Za-z0-9_.-]{2,32}$/;
  var ROLES = [['viewer', 'Viewer', 'Sees servers, logs and players'], ['user', 'User', 'Also starts, stops, makes backups and uses the console'], ['admin', 'Admin', 'Everything, including files, settings and users']];

  var css = document.createElement('style');
  css.textContent = [
    '#msmUsr{max-width:760px;font-size:.9rem}',
    '#msmUsr .card{background:var(--bg-card);border:1px solid var(--border);border-radius:10px;padding:1.25rem 1.4rem;margin-bottom:1rem}',
    '#msmUsr h3{margin:0 0 .6rem;font-size:1.05rem;display:flex;align-items:center;gap:.5rem}',
    '#msmUsr .mut{color:var(--text-muted);font-size:.8rem;font-weight:400}',
    '#msmUsr .ur{display:flex;align-items:center;gap:.8rem;padding:.65rem 0;border-top:1px solid #2c2c2c;flex-wrap:wrap}',
    '#msmUsr .av{width:34px;height:34px;border-radius:50%;background:rgba(34,197,94,.15);color:#4ade80;display:flex;align-items:center;justify-content:center;font-weight:600;font-size:.8rem;flex-shrink:0}',
    '#msmUsr .av.s{background:#2c2c2c;color:var(--text-muted)}',
    '#msmUsr .t{font-size:.68rem;padding:.05rem .5rem;border-radius:999px;border:1px solid var(--border);color:var(--text-muted);margin-left:.3rem}',
    '#msmUsr .t.y{border-color:rgba(34,197,94,.45);color:#4ade80}#msmUsr .t.s{border-color:rgba(251,191,36,.45);color:#fbbf24}',
    '#msmUsr .ac{margin-left:auto;display:flex;gap:.4rem;align-items:center}',
    '#msmUsr select,#msmUsr .inp{background:var(--bg-dark);border:1px solid var(--border);border-radius:6px;color:var(--text);font:inherit;outline:0}',
    '#msmUsr select{padding:.3rem .5rem;font-size:.8rem}#msmUsr select option{background:#222}',
    '#msmUsr .inp{padding:.5rem .6rem;min-width:0}#msmUsr .inp:focus,#msmUsr select:focus{border-color:var(--accent-green)}#msmUsr .inp.bad{border-color:var(--accent-red)}',
    '#msmUsr .ib{display:inline-flex;align-items:center;justify-content:center;gap:.3rem;height:30px;min-width:30px;padding:0 .65rem;background:transparent;border:1px solid var(--border);border-radius:6px;color:var(--text-muted);cursor:pointer;font:inherit;font-size:.8rem}',
    '#msmUsr .ib:hover{color:var(--text);border-color:#4a4a4a}#msmUsr .ib.r{color:#f87171}#msmUsr .ib[disabled]{opacity:.5;cursor:default}',
    '#msmUsr .rp{flex-basis:100%;display:flex;gap:.5rem;align-items:center;flex-wrap:wrap;padding:.4rem 0 .2rem 2.9rem}',
    '#msmUsr .roles{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:.5rem;margin-top:.75rem}@media(max-width:620px){#msmUsr .roles{grid-template-columns:1fr}}',
    '#msmUsr .role{border:1px solid var(--border);border-radius:8px;padding:.55rem .7rem;cursor:pointer;background:transparent;color:var(--text);text-align:left;font:inherit}',
    '#msmUsr .role:hover{border-color:#4a4a4a}#msmUsr .role.on{border-color:var(--accent-green);background:rgba(34,197,94,.06)}',
    '#msmUsr .role b{display:block;font-weight:600;margin-bottom:.1rem}#msmUsr .role span{font-size:.75rem;color:var(--text-muted)}',
    '#msmUsr .msg{font-size:.8rem;margin-top:.5rem;min-height:1em}#msmUsr .msg.ok{color:var(--accent-green)}#msmUsr .msg.bad{color:var(--accent-red)}',
    '#msmUsr .lockico{color:#6b6b6b;display:flex}'
  ].join('\n');
  document.head.appendChild(css);

  var ICON = {
    robot: '<path d="M6 6a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2zM12 2v2M9 12v9M15 12v9M5 16l4-2M15 14l4 2M9 18h6M10 8v.01M14 8v.01"/>',
    lock: '<rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/>',
    trash: '<path d="M4 7h16M10 11v6M14 11v6M5 7l1 12a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2l1-12M9 7V4h6v3"/>'
  };
  function ic(n) { return '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' + ICON[n] + '</svg>'; }

  var ui = document.createElement('div');
  ui.id = 'msmUsr';
  ui.innerHTML =
    '<div class="card"><h3>Users <span class="mut" id="usCount"></span></h3><div id="usList"><div class="mut" style="padding:.6rem 0">Loading…</div></div></div>' +
    '<div class="card"><h3>Add a user</h3>' +
      '<div style="display:flex;gap:.5rem;flex-wrap:wrap"><input class="inp" id="usName" placeholder="Username" autocomplete="off" maxlength="32" style="flex:1 1 180px">' +
      '<input class="inp" id="usPass" type="password" placeholder="Password (' + MIN + '+ characters)" autocomplete="new-password" style="flex:1 1 220px"></div>' +
      '<div class="roles" id="usRoles" role="radiogroup" aria-label="Role"></div>' +
      '<button class="btn btn-primary" id="usAdd" type="button" style="margin-top:.9rem">Add user</button><div class="msg" id="usMsg"></div>' +
    '</div>';
  oldWrap.style.display = 'none';
  pane.insertBefore(ui, oldWrap);

  var $ = function (id) { return document.getElementById(id); };
  var tok = function () { try { return localStorage.getItem('token') || ''; } catch (e) { return ''; } };
  var toast = function (t, k) { if (window.msmToast) window.msmToast(t, k); };
  var me = ''; try { me = localStorage.getItem('username') || ''; } catch (e) {}
  var systemUser = null, newRole = 'user', with2fa = [];
  function el(tag, cls, text) { var e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; }
  function roleName(r) { var x = ROLES.filter(function (y) { return y[0] === r; })[0]; return x ? x[1] : r; }

  ROLES.forEach(function (r) {
    var b = el('button', 'role' + (r[0] === newRole ? ' on' : '')); b.type = 'button'; b.setAttribute('role', 'radio'); b.setAttribute('aria-checked', r[0] === newRole ? 'true' : 'false');
    b.appendChild(el('b', null, r[1])); b.appendChild(el('span', null, r[2]));
    b.onclick = function () { newRole = r[0]; Array.prototype.forEach.call($('usRoles').children, function (c) { var on = c === b; c.classList.toggle('on', on); c.setAttribute('aria-checked', on ? 'true' : 'false'); }); };
    $('usRoles').appendChild(b);
  });

  async function getSystemUser() {
    if (systemUser !== null) return systemUser;
    try { var r = await fetch('/__msm/api/system-user', { headers: { Authorization: 'Bearer ' + tok() } }); systemUser = r.ok ? ((await r.json()).username || '') : ''; }
    catch (e) { systemUser = ''; }
    return systemUser;
  }

  async function load() {
    try {
      var rs = await Promise.all([apiFetch('/settings/users'), getSystemUser(), fetch('/__msm/api/2fa', { headers: { Authorization: 'Bearer ' + tok() } }).then(function (r) { return r.ok ? r.json() : {}; }).catch(function () { return {}; })]);
      with2fa = (rs[2] && rs[2].users_with_2fa) || [];
      if (!rs[0].ok) { $('usList').innerHTML = '<div class="mut" style="padding:.6rem 0">Only admins can manage users.</div>'; return; }
      render(((await rs[0].json()).users) || []);
    } catch (e) { console.error('Failed to load users:', e); }
  }

  function render(users) {
    users = users.slice().sort(function (a, b) {
      var ra = a.username === me ? 0 : a.username === systemUser ? 2 : 1, rb = b.username === me ? 0 : b.username === systemUser ? 2 : 1;
      return ra - rb || a.username.localeCompare(b.username);
    });
    $('usCount').textContent = users.length + (users.length === 1 ? ' account' : ' accounts');
    var list = $('usList'); list.textContent = '';
    users.forEach(function (u) {
      var isMe = u.username === me, isSys = !!systemUser && u.username === systemUser;
      var row = el('div', 'ur');
      var av = el('div', 'av' + (isSys ? ' s' : ''));
      if (isSys) av.innerHTML = ic('robot'); else av.textContent = (u.display_name || u.username).charAt(0).toUpperCase();
      var info = el('div'); info.style.minWidth = '0';
      var nm = el('div'); nm.appendChild(el('span', null, u.username));
      if (isMe) nm.appendChild(el('span', 't y', 'You'));
      if (isSys) nm.appendChild(el('span', 't s', 'System'));
      var has2 = with2fa.indexOf(u.username.toLowerCase()) > -1;
      if (has2) nm.appendChild(el('span', 't y', '2FA'));
      info.appendChild(nm);
      info.appendChild(el('div', 'mut', isSys ? 'Used by auto-updates, backups and the extra tabs · locked here' : (u.display_name ? u.display_name + ' · ' : '') + roleName(u.permission_level)));
      var ac = el('div', 'ac');
      if (isSys) { var lk = el('span', 'lockico'); lk.innerHTML = ic('lock'); lk.title = 'Changing this account would break auto-updates'; ac.appendChild(lk); }
      else {
        if (!isMe) {
          var sel = el('select'); sel.setAttribute('aria-label', 'Role for ' + u.username);
          ROLES.forEach(function (r) { var o = el('option', null, r[1]); o.value = r[0]; if (r[0] === u.permission_level) o.selected = true; sel.appendChild(o); });
          sel.onchange = function () { setRole(u.username, sel.value, sel, u.permission_level); };
          ac.appendChild(sel);
        }
        var rp = el('button', 'ib', 'Reset password'); rp.type = 'button'; rp.onclick = function () { resetRow(row, u.username, isMe); };
        ac.appendChild(rp);
        if (has2 && !isMe) { var r2 = el('button', 'ib', 'Reset 2FA'); r2.type = 'button'; r2.title = 'For when they lost their phone'; r2.onclick = function () { reset2fa(u.username); }; ac.appendChild(r2); }
        if (!isMe) { var del = el('button', 'ib r'); del.type = 'button'; del.innerHTML = ic('trash'); del.title = 'Delete ' + u.username; del.setAttribute('aria-label', 'Delete ' + u.username); del.onclick = function () { remove(u.username); }; ac.appendChild(del); }
      }
      row.appendChild(av); row.appendChild(info); row.appendChild(ac);
      list.appendChild(row);
    });
  }

  async function setRole(name, role, sel, old) {
    sel.disabled = true;
    try {
      var r = await apiFetch('/settings/users/' + encodeURIComponent(name) + '/role', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ permission_level: role }) });
      var d = {}; try { d = await r.json(); } catch (e) {}
      if (!r.ok) throw new Error(d.error || 'HTTP ' + r.status);
      toast(name + ' is now ' + roleName(role)); load();
    } catch (e) { toast("Couldn't change the role: " + e.message, 'error'); sel.value = old; sel.disabled = false; }
  }

  function resetRow(row, name, isMe) {
    var open = row.querySelector('.rp'); if (open) { open.remove(); return; }
    var box = el('div', 'rp');
    var inp = el('input', 'inp'); inp.type = 'password'; inp.placeholder = 'New password for ' + name + ' (' + MIN + '+)'; inp.autocomplete = 'new-password'; inp.style.flex = '1 1 220px';
    var go = el('button', 'btn btn-primary', 'Set password'); go.type = 'button';
    var cancel = el('button', 'ib', 'Cancel'); cancel.type = 'button'; cancel.onclick = function () { box.remove(); };
    var m = el('span', 'mut', isMe ? 'Use Profile to change your own password with your current one.' : name + ' gets signed out everywhere.');
    if (isMe) m.style.flexBasis = '100%';
    async function doIt() {
      if (inp.value.length < MIN) { inp.classList.add('bad'); m.textContent = 'At least ' + MIN + ' characters'; m.style.color = 'var(--accent-red)'; return; }
      go.disabled = true;
      try {
        var r = await apiFetch('/settings/users/' + encodeURIComponent(name) + '/password', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ password: inp.value }) });
        var d = {}; try { d = await r.json(); } catch (e) {}
        if (!r.ok) throw new Error(d.error || 'HTTP ' + r.status);
        box.remove(); toast('New password set for ' + name);
      } catch (e) { m.textContent = "Couldn't set it: " + e.message; m.style.color = 'var(--accent-red)'; go.disabled = false; }
    }
    go.onclick = doIt;
    inp.addEventListener('keydown', function (e) { if (e.key === 'Enter') doIt(); if (e.key === 'Escape') box.remove(); });
    inp.addEventListener('input', function () { inp.classList.remove('bad'); m.style.color = ''; m.textContent = name + ' gets signed out everywhere.'; });
    box.appendChild(inp); box.appendChild(go); box.appendChild(cancel); box.appendChild(m);
    row.appendChild(box); inp.focus();
  }

  async function reset2fa(name) {
    var ok = await window.msmConfirm({ title: 'Turn off two-factor login for ' + name + '?', message: name + ' can then sign in with just their password, and can set up a new phone in Profile.', confirmText: 'Turn off 2FA', danger: true });
    if (!ok) return;
    try {
      var r = await fetch('/__msm/api/2fa/reset/' + encodeURIComponent(name), { method: 'POST', headers: { Authorization: 'Bearer ' + tok() } });
      var d = {}; try { d = await r.json(); } catch (e) {}
      if (!r.ok) throw new Error(d.error || 'HTTP ' + r.status);
      toast('Two-factor login turned off for ' + name); load();
    } catch (e) { toast("Couldn't reset: " + e.message, 'error'); }
  }

  async function remove(name) {
    var ok = await window.msmConfirm({ title: 'Delete ' + name + '?', message: name + ' can no longer sign in. This can\'t be undone.', confirmText: 'Delete', danger: true, requireText: name });
    if (!ok) return;
    try {
      var r = await apiFetch('/settings/users/' + encodeURIComponent(name), { method: 'DELETE' });
      var d = {}; try { d = await r.json(); } catch (e) {}
      if (!r.ok) throw new Error(d.error || 'HTTP ' + r.status);
      toast(name + ' deleted'); load();
    } catch (e) { toast("Couldn't delete: " + e.message, 'error'); }
  }

  function addMsg(t, k) { var m = $('usMsg'); m.className = 'msg' + (k ? ' ' + k : ''); m.textContent = t || ''; }
  $('usAdd').addEventListener('click', async function () {
    var n = $('usName').value.trim(), p = $('usPass').value;
    $('usName').classList.remove('bad'); $('usPass').classList.remove('bad');
    if (!NAME.test(n)) { $('usName').classList.add('bad'); addMsg('Usernames use 2–32 letters, numbers, dots, dashes or _', 'bad'); $('usName').focus(); return; }
    if (p.length < MIN) { $('usPass').classList.add('bad'); addMsg('The password needs at least ' + MIN + ' characters', 'bad'); $('usPass').focus(); return; }
    var b = this; b.disabled = true;
    try {
      var r = await apiFetch('/settings/users', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ username: n, password: p, permission_level: newRole }) });
      var d = {}; try { d = await r.json(); } catch (e) {}
      if (!r.ok) throw new Error(d.error || 'HTTP ' + r.status);
      $('usName').value = ''; $('usPass').value = ''; addMsg(n + ' added as ' + roleName(newRole), 'ok'); load();
    } catch (e) { addMsg("Couldn't add: " + e.message, 'bad'); }
    b.disabled = false;
  });
  ['usName', 'usPass'].forEach(function (id) { $(id).addEventListener('input', function () { this.classList.remove('bad'); addMsg(''); }); });
  $('usPass').addEventListener('keydown', function (e) { if (e.key === 'Enter') $('usAdd').click(); });

  window.loadSettingsUsers = load;
  if (document.readyState !== 'loading') load();
})();
