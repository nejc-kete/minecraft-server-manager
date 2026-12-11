/* mc-web-manager UI add-on: better Players tab.
 * Tabs with counts, search, player rows with online/last-seen and OP/Whitelisted/
 * Banned badges, on/off buttons for Op and Whitelist, Kick, ban with reason.
 * While the server runs, changes go through console commands (so Minecraft applies
 * them at once and stores real player IDs); while stopped, the panel edits the
 * files and the panel fills in missing IDs. Names are only inserted as text.
 */
(function () {
  'use strict';
  var sec = document.getElementById('section-players');
  if (!sec || typeof window.apiFetch !== 'function') return;

  var css = document.createElement('style');
  css.textContent = [
    '#msmPl{padding:1rem;font-size:.9rem}',
    '#msmPl .row{display:flex;align-items:center;gap:.5rem;flex-wrap:wrap}',
    '#msmPl .seg{display:flex;gap:2px;background:var(--bg-dark);border:1px solid var(--border);border-radius:8px;padding:3px;flex-wrap:wrap}',
    '#msmPl .seg button{background:none;border:0;color:var(--text-muted);font:inherit;font-size:.82rem;padding:.35rem .75rem;border-radius:6px;cursor:pointer}',
    '#msmPl .seg button:hover{color:var(--text)}#msmPl .seg button.on{background:#2c2c2c;color:var(--text)}',
    '#msmPl .seg b{font-weight:400;color:#6b6b6b;margin-left:.35rem}',
    '#msmPl .in{display:flex;align-items:center;gap:.4rem;background:var(--bg-dark);border:1px solid var(--border);border-radius:6px;padding:0 .6rem;height:34px;box-sizing:border-box}',
    '#msmPl .in:focus-within{border-color:var(--accent-green)}',
    '#msmPl .in input,#msmPl .in select{background:transparent;border:0;outline:0;color:var(--text);font:inherit;min-width:0}',
    '#msmPl .in select option{background:#222}',
    '#msmPl .note{display:flex;align-items:center;gap:.5rem;background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:.5rem .75rem;margin-top:.75rem;font-size:.8rem;color:var(--text-muted)}',
    '#msmPl .note.warn{border-color:rgba(251,191,36,.35);color:#fbbf24}',
    '#msmPl .note button{margin-left:auto}',
    '#msmPl .pr{display:flex;align-items:center;gap:.8rem;padding:.6rem .35rem;border-bottom:1px solid #2a2a2a}',
    '#msmPl .pr:last-child{border-bottom:0}',
    '#msmPl .av{width:32px;height:32px;border-radius:7px;background:#2c2c2c;color:var(--text-muted);display:flex;align-items:center;justify-content:center;font-weight:600;font-size:.8rem;flex-shrink:0}',
    '#msmPl .av.on{background:rgba(34,197,94,.15);color:#4ade80}',
    '#msmPl .nm{display:flex;align-items:center;gap:.4rem;flex-wrap:wrap}',
    '#msmPl .mut{color:var(--text-muted);font-size:.78rem}',
    '#msmPl .dot{width:7px;height:7px;border-radius:50%;background:#22c55e;display:inline-block;margin-right:.35rem;vertical-align:1px}',
    '#msmPl .b{font-size:.68rem;padding:.05rem .5rem;border-radius:999px;border:1px solid var(--border);color:var(--text-muted)}',
    '#msmPl .b.op{border-color:rgba(251,191,36,.45);color:#fbbf24}#msmPl .b.wl{border-color:rgba(34,197,94,.45);color:#4ade80}#msmPl .b.bn{border-color:rgba(248,113,113,.45);color:#f87171}',
    '#msmPl .ac{display:flex;gap:.35rem;margin-left:auto;flex-shrink:0;align-items:center}',
    '#msmPl .ib{display:inline-flex;align-items:center;justify-content:center;gap:.3rem;height:30px;min-width:30px;padding:0 .65rem;background:transparent;border:1px solid var(--border);border-radius:6px;color:var(--text-muted);cursor:pointer;font:inherit;font-size:.8rem}',
    '#msmPl .ib:hover{color:var(--text);border-color:#4a4a4a}',
    '#msmPl .ib.op{border-color:#fbbf24;color:#fbbf24}#msmPl .ib.wl{border-color:#22c55e;color:#4ade80}#msmPl .ib.r{color:#f87171}',
    '#msmPl .ib[disabled]{opacity:.5;cursor:default}',
    '#msmPl .empty{padding:1.25rem .35rem;color:var(--text-muted)}',
    '#mpMenu{position:fixed;z-index:9999;background:#262626;border:1px solid var(--border);border-radius:8px;padding:.3rem;min-width:170px;box-shadow:0 8px 24px rgba(0,0,0,.4)}',
    '#mpMenu button{display:block;width:100%;background:none;border:0;color:var(--text);font:inherit;font-size:.85rem;padding:.45rem .6rem;border-radius:5px;cursor:pointer;text-align:left}',
    '#mpMenu button:hover{background:rgba(255,255,255,.07)}#mpMenu button.r{color:#f87171}',
    '@media(max-width:640px){#msmPl .pr{flex-wrap:wrap}#msmPl .ac{margin-left:0}}'
  ].join('\n');
  document.head.appendChild(css);

  var DOTS = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" aria-hidden="true"><path d="M5 12h.01M12 12h.01M19 12h.01"/></svg>';
  var SEARCH = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true" style="color:var(--text-muted);flex-shrink:0"><path d="M10 4a6 6 0 1 0 0 12a6 6 0 0 0 0-12zM21 21l-6.5-6.5"/></svg>';

  var ui = document.createElement('div');
  ui.id = 'msmPl';
  ui.innerHTML =
    '<div class="row"><div class="seg" id="mpTabs" role="tablist">' +
      '<button type="button" data-t="players" class="on">Players<b></b></button>' +
      '<button type="button" data-t="whitelist">Whitelist<b></b></button>' +
      '<button type="button" data-t="ops">Ops<b></b></button>' +
      '<button type="button" data-t="banned_players">Bans<b></b></button>' +
      '<button type="button" data-t="banned_ips">IP bans<b></b></button></div>' +
      '<div class="in" style="margin-left:auto;flex:0 1 220px">' + SEARCH + '<input id="mpQ" type="search" placeholder="Search players" autocomplete="off" style="flex:1"></div></div>' +
    '<div id="mpNote"></div>' +
    '<div id="mpList" style="margin-top:.4rem"><div class="empty">Loading…</div></div>' +
    '<div class="row" style="margin-top:.9rem"><div class="in" style="flex:1 1 220px"><input id="mpAdd" placeholder="Add a player by name" autocomplete="off" style="flex:1" maxlength="40"></div>' +
      '<div class="in"><select id="mpTo" aria-label="Add to list"><option value="whitelist">to Whitelist</option><option value="ops">as Op</option><option value="banned_players">to Bans</option><option value="banned_ips">IP ban</option></select></div>' +
      '<button class="btn btn-primary" id="mpAddBtn" type="button">Add</button></div>' +
    '<div class="mut" id="mpAddMsg" style="margin-top:.35rem;min-height:1em"></div>';
  Array.prototype.forEach.call(sec.children, function (c) { c.style.display = 'none'; });
  sec.insertBefore(ui, sec.firstChild);

  var $ = function (id) { return document.getElementById(id); };
  var tok = function () { try { return localStorage.getItem('token') || ''; } catch (e) { return ''; } };
  var toast = function (t, k) { if (window.msmToast) window.msmToast(t, k); };
  var NAME = /^[A-Za-z0-9_.]{1,32}$/, IP = /^(\d{1,3}\.){3}\d{1,3}$|^[0-9a-fA-F:]{2,39}$/;
  var st = { tab: 'players', q: '', running: false, info: null };

  function lc(s) { return String(s || '').toLowerCase(); }
  function inList(key, name) { return !!(st.info && st.info.lists[key].some(function (e) { return lc(e.name) === lc(name); })); }
  function pad(n) { return (n < 10 ? '0' : '') + n; }
  function seen(ts) {
    if (!ts) return 'Never seen on this server';
    var d = new Date(ts * 1000), now = new Date(), s = (now - d) / 1000;
    var day = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime(), hm = pad(d.getHours()) + ':' + pad(d.getMinutes());
    if (s < 3600) return 'Last seen ' + Math.max(1, Math.round(s / 60)) + ' min ago';
    if (d.getTime() >= day) return 'Last seen today ' + hm;
    if (d.getTime() >= day - 86400000) return 'Last seen yesterday ' + hm;
    var n = Math.round(s / 86400);
    return n < 14 ? 'Last seen ' + n + ' days ago' : 'Last seen ' + d.toLocaleDateString(undefined, { day: 'numeric', month: 'short' });
  }

  async function load() {
    try {
      var rs = await Promise.all([
        fetch('/servers/' + encodeURIComponent(serverId) + '/players/info', { headers: { Authorization: 'Bearer ' + tok() }, cache: 'no-store' }),
        apiFetch('/servers/' + serverId)
      ]);
      if (rs[1].ok) { var s = await rs[1].json(); st.running = s.status === 'Running'; }
      if (!rs[0].ok) { $('mpList').innerHTML = '<div class="empty">Couldn\'t load players.</div>'; return; }
      st.info = await rs[0].json();
      render();
    } catch (e) { console.error('Failed to load players:', e); }
  }

  // everyone we know about: usercache + anyone on a list
  function people() {
    var map = {};
    (st.info.known || []).forEach(function (k) { map[lc(k.name)] = { name: k.name, uuid: k.uuid, last: k.last_seen }; });
    ['ops', 'whitelist', 'banned_players'].forEach(function (key) {
      st.info.lists[key].forEach(function (e) { if (e.name && !map[lc(e.name)]) map[lc(e.name)] = { name: e.name, uuid: e.uuid || '', last: null }; });
    });
    var on = {}; (st.info.online || []).forEach(function (n) { on[n] = 1; });
    return Object.keys(map).map(function (k) { var p = map[k]; p.online = st.running && !!on[k]; return p; })
      .sort(function (a, b) { return (b.online - a.online) || ((b.last || 0) - (a.last || 0)) || a.name.localeCompare(b.name); });
  }

  function render() {
    var I = st.info, L = I.lists;
    var counts = { players: people().length, whitelist: L.whitelist.length, ops: L.ops.length, banned_players: L.banned_players.length, banned_ips: L.banned_ips.length };
    Array.prototype.forEach.call($('mpTabs').querySelectorAll('button'), function (b) {
      var t = b.getAttribute('data-t'); b.classList.toggle('on', t === st.tab); b.querySelector('b').textContent = counts[t];
    });
    // note line
    var note = $('mpNote'); note.textContent = '';
    var n = document.createElement('div'); n.className = 'note';
    if (I.missing_ids && !st.running) {
      n.className = 'note warn';
      n.appendChild(document.createTextNode(I.missing_ids + (I.missing_ids === 1 ? ' entry is' : ' entries are') + ' missing a player ID, so Minecraft ignores ' + (I.missing_ids === 1 ? 'it' : 'them') + '.'));
      var fx = document.createElement('button'); fx.className = 'ib'; fx.type = 'button'; fx.textContent = 'Fix now'; fx.onclick = fixIds; n.appendChild(fx);
    } else if (I.missing_ids && st.running) {
      n.className = 'note warn';
      n.textContent = I.missing_ids + (I.missing_ids === 1 ? ' entry is' : ' entries are') + ' missing a player ID. Remove and add again while the server runs, or stop it and use Fix now.';
    } else {
      n.textContent = st.running ? 'The server is running, so changes go through the console and apply at once.' : 'The server is stopped. Changes are saved to the list files and apply when it starts.';
    }
    if (st.tab === 'whitelist') {
      // remind when whitelist is off
      n.textContent += ' Turn on "Whitelist only" in Config for the whitelist to take effect.';
    }
    note.appendChild(n);

    var list = $('mpList'); list.textContent = '';
    var q = lc(st.q), rows = [];
    if (st.tab === 'players') rows = people().filter(function (p) { return !q || lc(p.name).indexOf(q) > -1; }).map(playerRow);
    else rows = L[st.tab].filter(function (e) { return !q || lc(e.name || e.ip).indexOf(q) > -1; }).map(function (e) { return listRow(st.tab, e); });
    if (!rows.length) {
      var em = document.createElement('div'); em.className = 'empty';
      em.textContent = q ? 'No one matches "' + st.q + '".' : { players: 'No one has joined this server yet.', whitelist: 'The whitelist is empty.', ops: 'No ops yet.', banned_players: 'No one is banned.', banned_ips: 'No IP addresses are banned.' }[st.tab];
      list.appendChild(em);
    } else rows.forEach(function (r) { list.appendChild(r); });
    $('mpTo').value = st.tab === 'players' ? 'whitelist' : st.tab;
  }

  function el(tag, cls, text) { var e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; }
  function btn(text, cls, fn, title) { var b = el('button', 'ib' + (cls ? ' ' + cls : ''), text); b.type = 'button'; if (title) b.title = title; b.onclick = function (e) { e.stopPropagation(); fn(b); }; return b; }

  function playerRow(p) {
    var r = el('div', 'pr');
    var av = el('div', 'av' + (p.online ? ' on' : ''), (p.name[0] || '?').toUpperCase());
    var info = el('div'); info.style.minWidth = '0';
    var nm = el('div', 'nm'); nm.appendChild(el('span', null, p.name));
    var isOp = inList('ops', p.name), isWl = inList('whitelist', p.name), isBan = inList('banned_players', p.name);
    if (isOp) nm.appendChild(el('span', 'b op', 'OP'));
    if (isWl) nm.appendChild(el('span', 'b wl', 'Whitelisted'));
    if (isBan) nm.appendChild(el('span', 'b bn', 'Banned'));
    var sub = el('div', 'mut');
    if (p.online) { sub.appendChild(el('span', 'dot')); sub.appendChild(document.createTextNode('Online now' + (st.info.joined_at[lc(p.name)] ? ' · joined ' + st.info.joined_at[lc(p.name)] : ''))); }
    else sub.textContent = seen(p.last);
    info.appendChild(nm); info.appendChild(sub);
    var ac = el('div', 'ac');
    ac.appendChild(btn('Op', isOp ? 'op' : '', function (b) { act(isOp ? 'remove' : 'add', 'ops', p.name, b); }, isOp ? 'Remove op' : 'Make op'));
    ac.appendChild(btn('Whitelist', isWl ? 'wl' : '', function (b) { act(isWl ? 'remove' : 'add', 'whitelist', p.name, b); }, isWl ? 'Remove from whitelist' : 'Add to whitelist'));
    if (p.online) ac.appendChild(btn('Kick', '', function (b) { kick(p.name, b); }));
    var more = btn('', '', function (b) { menu(b, p, isBan); }, 'More'); more.innerHTML = DOTS; more.setAttribute('aria-label', 'More for ' + p.name);
    ac.appendChild(more);
    r.appendChild(av); r.appendChild(info); r.appendChild(ac);
    return r;
  }

  function listRow(key, e) {
    var r = el('div', 'pr'), name = e.name || e.ip || '?';
    r.appendChild(el('div', 'av', key === 'banned_ips' ? '#' : name[0].toUpperCase()));
    var info = el('div'); info.style.minWidth = '0';
    var nm = el('div', 'nm'); nm.appendChild(el('span', null, name));
    if (key !== 'banned_ips' && !e.uuid) nm.appendChild(el('span', 'b bn', 'No player ID'));
    info.appendChild(nm);
    var bits = [];
    if (key === 'ops' && e.level) bits.push('Level ' + e.level);
    if (e.reason) bits.push(e.reason);
    if (e.source && e.source !== 'Server') bits.push('by ' + e.source);
    if (e.created) bits.push(String(e.created).slice(0, 10));
    if (bits.length) info.appendChild(el('div', 'mut', bits.join(' · ')));
    var ac = el('div', 'ac');
    var label = { whitelist: 'Remove', ops: 'Remove op', banned_players: 'Unban', banned_ips: 'Unban' }[key];
    ac.appendChild(btn(label, key.indexOf('banned') === 0 ? '' : 'r', function (b) { act('remove', key, name, b); }));
    r.appendChild(info); r.appendChild(ac);
    return r;
  }

  // ---- actions
  function cmdFor(action, list, name, reason) {
    if (list === 'ops') return (action === 'add' ? 'op ' : 'deop ') + name;
    if (list === 'whitelist') return 'whitelist ' + (action === 'add' ? 'add ' : 'remove ') + name;
    if (list === 'banned_players') return action === 'add' ? 'ban ' + name + (reason ? ' ' + reason : '') : 'pardon ' + name;
    if (list === 'banned_ips') return action === 'add' ? 'ban-ip ' + name + (reason ? ' ' + reason : '') : 'pardon-ip ' + name;
  }
  async function act(action, list, name, b, reason) {
    if (!(list === 'banned_ips' ? IP.test(name) || NAME.test(name) : NAME.test(name))) { toast('That doesn\'t look like a player name', 'error'); return false; }
    if (reason) reason = reason.replace(/[\r\n]/g, ' ').slice(0, 120);
    if (b) b.disabled = true;
    try {
      var r;
      if (st.running) {
        r = await apiFetch('/servers/' + serverId + '/cmd', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ cmd: cmdFor(action, list, name, reason) }) });
      } else {
        var body = { action: action, list: list, name: name };
        if (reason) body.reason = reason;
        r = await apiFetch('/servers/' + serverId + '/players', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
        if (r.ok && action === 'add' && list !== 'banned_ips') {
          var fx = await fetch('/servers/' + encodeURIComponent(serverId) + '/players/fix-ids', { method: 'POST', headers: { Authorization: 'Bearer ' + tok() } });
          var fd = fx.ok ? await fx.json() : null;
          if (fd && fd.unknown && fd.unknown.map(lc).indexOf(lc(name)) > -1) toast(name + ' has never joined, so their player ID is unknown. Add them while the server is running instead.', 'error');
        }
      }
      if (!r.ok) { var d = {}; try { d = await r.json(); } catch (e) {} throw new Error(d.error || 'HTTP ' + r.status); }
      var words = { ops: action === 'add' ? 'is now an op' : 'is no longer an op', whitelist: action === 'add' ? 'added to the whitelist' : 'removed from the whitelist', banned_players: action === 'add' ? 'banned' : 'unbanned', banned_ips: action === 'add' ? 'banned' : 'unbanned' }[list];
      toast(name + ' ' + words);
      await new Promise(function (res) { setTimeout(res, st.running ? 1200 : 200); });
      await load();
      return true;
    } catch (e) { toast("Couldn't change " + name + ': ' + e.message, 'error'); if (b) b.disabled = false; return false; }
  }
  async function kick(name, b) {
    var ok = await window.msmConfirm({ title: 'Kick ' + name + '?', message: name + ' is disconnected and can join again right away.', confirmText: 'Kick', danger: true });
    if (!ok) return;
    b.disabled = true;
    try {
      await apiFetch('/servers/' + serverId + '/cmd', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ cmd: 'kick ' + name }) });
      toast(name + ' kicked');
      setTimeout(load, 1500);
    } catch (e) { toast("Couldn't kick: " + e.message, 'error'); b.disabled = false; }
  }
  async function ban(name) {
    var reason = window.prompt('Ban ' + name + '? Reason (optional):', '');
    if (reason === null) return;
    await act('add', 'banned_players', name, null, reason.trim() || 'Banned by an admin');
  }
  async function fixIds() {
    try {
      var r = await fetch('/servers/' + encodeURIComponent(serverId) + '/players/fix-ids', { method: 'POST', headers: { Authorization: 'Bearer ' + tok() } });
      var d = {}; try { d = await r.json(); } catch (e) {}
      if (!r.ok) throw new Error(d.error || 'HTTP ' + r.status);
      toast('Fixed ' + d.fixed + (d.unknown && d.unknown.length ? ' · unknown: ' + d.unknown.join(', ') : ''), d.unknown && d.unknown.length ? 'error' : undefined);
      load();
    } catch (e) { toast("Couldn't fix: " + e.message, 'error'); }
  }

  function closeMenu() { var m = $('mpMenu'); if (m) m.remove(); document.removeEventListener('click', closeMenu, true); }
  function menu(anchor, p, isBan) {
    closeMenu();
    var m = el('div'); m.id = 'mpMenu'; m.setAttribute('role', 'menu');
    function item(t, fn, cls) { var b = el('button', cls || '', t); b.type = 'button'; b.setAttribute('role', 'menuitem'); b.onclick = function (e) { e.stopPropagation(); closeMenu(); fn(); }; m.appendChild(b); }
    if (isBan) item('Unban', function () { act('remove', 'banned_players', p.name); });
    else item('Ban…', function () { ban(p.name); }, 'r');
    if (p.uuid) item('Copy player ID', function () { try { navigator.clipboard.writeText(p.uuid); toast('Copied ' + p.uuid); } catch (e) {} });
    document.body.appendChild(m);
    var r = anchor.getBoundingClientRect(), mh = m.offsetHeight, mw = m.offsetWidth;
    var top = r.bottom + 4; if (top + mh > window.innerHeight - 8) top = Math.max(8, r.top - mh - 4);
    m.style.top = top + 'px'; m.style.left = Math.max(8, Math.min(r.right - mw, window.innerWidth - mw - 8)) + 'px';
    setTimeout(function () { document.addEventListener('click', closeMenu, true); }, 0);
  }
  document.addEventListener('keydown', function (e) { if (e.key === 'Escape') closeMenu(); });

  // ---- wiring
  $('mpTabs').addEventListener('click', function (e) { var b = e.target.closest('button[data-t]'); if (!b) return; st.tab = b.getAttribute('data-t'); if (st.info) render(); });
  var qT; $('mpQ').addEventListener('input', function () { var v = this.value; clearTimeout(qT); qT = setTimeout(function () { st.q = v; if (st.info) render(); }, 120); });
  async function addFromBox() {
    var name = $('mpAdd').value.trim(), to = $('mpTo').value, msg = $('mpAddMsg');
    msg.textContent = '';
    if (!name) { msg.style.color = 'var(--accent-red)'; msg.textContent = 'Enter a player name first'; $('mpAdd').focus(); return; }
    var okName = to === 'banned_ips' ? (IP.test(name) || NAME.test(name)) : NAME.test(name);
    if (!okName) { msg.style.color = 'var(--accent-red)'; msg.textContent = to === 'banned_ips' ? 'Enter an IP address like 203.0.113.5, or a player name' : 'Player names use letters, numbers and _ only'; return; }
    if (to === 'banned_players') return ban(name).then(function () { $('mpAdd').value = ''; });
    if (await act('add', to, name, $('mpAddBtn'))) { $('mpAdd').value = ''; }
    $('mpAddBtn').disabled = false;
  }
  $('mpAddBtn').addEventListener('click', addFromBox);
  $('mpAdd').addEventListener('keydown', function (e) { if (e.key === 'Enter') addFromBox(); });
  $('mpAdd').addEventListener('input', function () { $('mpAddMsg').textContent = ''; });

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
  window.loadPlayers = whenOpen(load);
  setInterval(function () { if (sec.offsetParent && !document.hidden) load(); }, 15000);
  // the panel's start-up code calls this for us; load here only if that already happened
  if (document.readyState !== 'loading') window.loadPlayers();
})();
