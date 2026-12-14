// Frontend HTML/CSS/JS constants

pub const HTML_LOGIN: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Minecraft Server Manager</title>
    <style>
        :root {
            --bg-dark: #171717;
            --bg-card: #222222;
            --border: #383838;
            --text: #f8fafc;
            --text-muted: #9b9b9b;
            --accent-green: #22c55e;
        }
        * { margin: 0; padding: 0; box-sizing: border-box; }
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            color: var(--text);
            min-height: 100vh;
            display: flex;
            justify-content: center;
            align-items: center;
            padding: 1.5rem;
            background:
                
                
                var(--bg-dark);
        }
        .card {
            background: var(--bg-card);
            border: 1px solid var(--border);
            padding: 2.25rem;
            border-radius: 12px;
            box-shadow: 0 20px 45px rgba(0,0,0,0.45);
            width: 100%;
            max-width: 400px;
        }
        .brand { display: flex; align-items: center; gap: 0.85rem; margin-bottom: 1.75rem; }
        .brand-mark {
            width: 46px; height: 46px; flex-shrink: 0;
            display: flex; align-items: center; justify-content: center;
            background: rgba(34,197,94,0.12);
            border: 1px solid rgba(34,197,94,0.35);
            border-radius: 10px;
        }
        .brand-mark svg { width: 26px; height: 26px; }
        h1 { font-size: 1.15rem; font-weight: 600; letter-spacing: -0.01em; line-height: 1.3; }
        .subtitle { color: var(--text-muted); font-size: 0.85rem; margin-top: 0.3rem; }
        .form-group { margin-bottom: 1rem; }
        label { display: block; margin-bottom: 0.4rem; color: var(--text-muted); font-size: 0.8rem; font-weight: 500; }
        input {
            width: 100%; padding: 0.75rem 0.85rem;
            background: var(--bg-dark);
            border: 1px solid var(--border);
            border-radius: 8px;
            color: var(--text);
            font-size: 1rem;
            font-family: inherit;
            transition: border-color 0.15s, box-shadow 0.15s;
        }
        input::placeholder { color: #64748b; }
        input:focus { outline: none; border-color: var(--accent-green); box-shadow: 0 0 0 3px rgba(34,197,94,0.15); }
        button {
            width: 100%; padding: 0.8rem;
            background: var(--accent-green); color: #052e16;
            border: none; border-radius: 8px;
            font-weight: 600; font-size: 0.95rem; font-family: inherit;
            cursor: pointer;
            transition: background 0.15s, transform 0.05s;
        }
        button:hover { background: #16a34a; }
        button:active { transform: translateY(1px); }
        button:disabled { opacity: 0.7; cursor: default; }
        .error {
            color: #fca5a5;
            background: rgba(239,68,68,0.1);
            border: 1px solid rgba(239,68,68,0.25);
            padding: 0.6rem 0.75rem; border-radius: 8px;
            margin-bottom: 1rem; font-size: 0.85rem; display: none;
        }
        .links { margin-top: 1.25rem; text-align: center; color: var(--text-muted); font-size: 0.8rem; }
        .version { margin-top: 1.5rem; text-align: center; color: #64748b; font-size: 0.7rem; letter-spacing: 0.04em; }

        /* ============ Mobile Responsive ============ */
        @media (max-width: 480px) {
            body { padding: 1rem; align-items: flex-start; padding-top: 12vh; }
            .card { padding: 1.5rem; max-width: none; }
            h1 { font-size: 1.05rem; }
            input { padding: 0.85rem; font-size: 16px; }
            button { padding: 0.85rem; font-size: 1rem; }
            label { font-size: 0.85rem; }
        }
    </style>
</head>
<body>
    <div class="card" id="loginCard">
        <div class="brand">
            <div class="brand-mark" style="display:none">
                
            </div>
            <div>
                <h1>Minecraft Server Manager</h1>
                <div class="subtitle">Sign in to manage your servers</div>
            </div>
        </div>
        <div id="error" class="error"></div>
        <form id="loginForm">
            <div class="form-group">
                <label for="username">Username</label>
                <input type="text" id="username" name="username" placeholder="admin" autocomplete="username" required>
            </div>
            <div class="form-group">
                <label for="password">Password</label>
                <input type="password" id="password" name="password" placeholder="••••••••" autocomplete="current-password" required>
            </div>
            <button type="submit">Sign in</button>
        </form>
        <div class="links">Accounts are created by an administrator.</div>
        <div class="version">MC WEB MANAGER &middot; v__VERSION__</div>
    </div>

    <script>
        (async () => {
            const t = localStorage.getItem('token');
            if (!t) return;
            const r = await fetch('/settings/profile', {headers: {'Authorization': 'Bearer ' + (t === 'cookie' ? '' : t)}});
            if (r.ok) window.location.href = '/dashboard';
            else {
                localStorage.removeItem('token');
                localStorage.removeItem('username');
                localStorage.removeItem('permission');
                fetch('/logout', {method: 'POST'});
            }
        })();

        document.getElementById('loginForm').onsubmit = async (e) => {
            e.preventDefault();
            const err = document.getElementById('error');
            const btn = e.target.querySelector('button');
            err.style.display = 'none';
            btn.disabled = true;
            btn.textContent = 'Signing in...';
            try {
                const form = new FormData(e.target);
                const res = await fetch('/login', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({
                        username: form.get('username'),
                        password: form.get('password')
                    })
                });
                const data = await res.json().catch(() => ({}));
                if (res.ok) {
                    localStorage.setItem('token', 'cookie');
                    localStorage.setItem('username', data.username);
                    localStorage.setItem('permission', data.permission_level);
                    window.location.href = '/dashboard';
                } else {
                    err.textContent = data.error || 'Login failed';
                    err.style.display = 'block';
                }
            } catch (ex) {
                err.textContent = 'Cannot reach the server';
                err.style.display = 'block';
            } finally {
                btn.disabled = false;
                btn.textContent = 'Sign in';
            }
        };

    </script>
</body>
</html>"##;


/// JS helpers shared by the dashboard and the server detail page.
/// Defined once so a fix applies to both pages.
pub const COMMON_CSS: &str = r##"        /* User menu (opened from the top bar profile block) */
        .user-menu-item { display: flex; align-items: center; gap: 0.5rem; width: 100%; padding: 0.55rem 0.6rem;
            background: none; border: none; color: var(--text); font-size: 0.85rem; text-align: left;
            border-radius: 6px; cursor: pointer; }
        .user-menu-item:hover { background: var(--bg-dark); }

        /* Avatar: the picture overlays the letter fallback, never sits beside it.
           Shared by both pages so the two can never drift apart. */
        .user-avatar { position: relative; overflow: hidden; flex: none; }
        .user-avatar > img { position: absolute; top: 0; left: 0; width: 100%; height: 100%;
            object-fit: cover; border-radius: 50%; }

        /* Toggle switch (genuine on/off settings) */
        .toggle-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 0.5rem 0.75rem; }
        .toggle-grid .switch-row { margin-bottom: 0; }
        @media (max-width: 768px) {
            .toggle-grid { grid-template-columns: 1fr; }
            .switch-row { font-size: 0.85rem; }
        }
        .switch-row {
            display: flex;
            align-items: center;
            justify-content: space-between;
            gap: 0.75rem;
            cursor: pointer;
            margin-bottom: 0.75rem;
            color: var(--text);
            font-size: 0.9rem;
            font-weight: 400;
        }
        .switch { position: relative; display: inline-block; width: 44px; height: 24px; flex-shrink: 0; }
        .switch input { opacity: 0; width: 0; height: 0; margin: 0; }
        .switch .slider {
            position: absolute; inset: 0;
            background: var(--bg-dark);
            border: 1px solid var(--border);
            border-radius: 24px;
            cursor: pointer;
        }
        .switch .slider::before {
            content: "";
            position: absolute;
            height: 18px; width: 18px;
            left: 2px; top: 2px;
            background: var(--text-muted);
            border-radius: 50%;
        }
        .switch input:checked + .slider {
            background: var(--accent-green);
            border-color: var(--accent-green);
        }
        .switch input:checked + .slider::before { transform: translateX(20px); background: #fff; }
        .switch input:focus-visible + .slider { outline: 2px solid var(--accent-green); outline-offset: 2px; }
        .switch input:disabled + .slider { opacity: 0.45; cursor: not-allowed; }
        /* Pop-up windows: one backdrop and one box for every dialog */
        .msm-ov { position: fixed; inset: 0; background: rgba(0,0,0,.6); display: flex; align-items: center; justify-content: center; z-index: 10000; padding: 1rem; animation: msmFade .12s ease-out; }
        .msm-box { position: relative; background: var(--bg-card); border: 1px solid var(--border); border-radius: 12px; width: 100%; max-width: 440px; padding: 1.4rem 1.5rem; color: var(--text); box-shadow: 0 20px 50px rgba(0,0,0,.5); animation: msmPop .14s ease-out; }
        @keyframes msmFade { from { opacity: 0 } to { opacity: 1 } }
        @keyframes msmPop { from { opacity: 0; transform: translateY(6px) scale(.98) } to { opacity: 1; transform: none } }
        /* Rules shared by several page scripts (written once here) */
        :is(#msmVerCard, #msmipCard):hover { border-color:#22c55e }
        :is(#msmVerCard, #msmipCard) .t { display:flex;align-items:center;gap:.45rem;font-size:.8rem;font-weight:600 }
        :is(#msmCfg, #msmLogs) .in { display:flex;align-items:center;gap:.4rem;background:var(--bg-dark);border:1px solid var(--border);border-radius:6px;padding:0 .6rem;min-height:36px;box-sizing:border-box }
        :is(#msmFl, #msmPl, #msmProf) .in:focus-within { border-color:var(--accent-green) }
        :is(#msmProf, #msmSet, #msmUsr) { max-width:1240px;font-size:.9rem;column-width:440px;column-gap:1rem }
        :is(#msmProf, #msmSet, #msmUsr) .card { break-inside:avoid;display:inline-block;width:100%;vertical-align:top }
        :is(#msmBk, #msmUpd) .mut { color:var(--text-muted);font-size:.8rem }
        :is(#msmBk, #msmFl, #msmLogs, #msmPl) { padding:1rem;font-size:.9rem }
        :is(#msmFl, #msmLogs, #msmPl) .row { display:flex;align-items:center;gap:.5rem;flex-wrap:wrap }
        :is(#msmFl, #msmPl) .in { display:flex;align-items:center;gap:.4rem;background:var(--bg-dark);border:1px solid var(--border);border-radius:6px;padding:0 .6rem;height:34px;box-sizing:border-box }
        /* Shared form pieces (instead of the same inline style everywhere) */
        .ui-input { width: 100%; padding: 0.5rem; background: var(--bg-dark); border: 1px solid var(--border); color: var(--text); border-radius: 4px; }
        .ui-label { display: block; margin-bottom: 0.3rem; color: var(--text-muted); font-size: 0.85rem; }
        .ui-note { color: var(--text-muted); font-size: 0.8rem; }
        .ui-card { background: var(--bg-card); border: 1px solid var(--border); border-radius: 8px; padding: 1rem; }
        /* One checkbox look for the whole panel (toggle switches excluded). */
        input[type="checkbox"]:not(.switch input) {
            appearance: none;
            -webkit-appearance: none;
            flex: none;
            width: 18px;
            height: 18px;
            margin: 0;
            border: 2px solid var(--border);
            border-radius: 5px;
            background: var(--bg-dark) center / 12px 12px no-repeat;
            cursor: pointer;
            vertical-align: middle;
            transition: border-color 0.15s, background-color 0.15s, transform 0.1s;
        }
        input[type="checkbox"]:not(.switch input):hover { border-color: var(--accent-green); background-color: rgba(34, 197, 94, 0.08); }
        input[type="checkbox"]:not(.switch input):active { transform: scale(0.92); }
        input[type="checkbox"]:not(.switch input):checked { border-color: var(--accent-green); background-color: var(--accent-green); background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Cpath d='M3.6 8.4l2.9 2.9 5.9-6.6' fill='none' stroke='%23111' stroke-width='2.3' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E"); }
        input[type="checkbox"]:not(.switch input):indeterminate { border-color: var(--accent-green); background-color: var(--accent-green); background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'%3E%3Cpath d='M4 8h8' fill='none' stroke='%23111' stroke-width='2.3' stroke-linecap='round'/%3E%3C/svg%3E"); }
        input[type="checkbox"]:not(.switch input):checked:hover,
        input[type="checkbox"]:not(.switch input):indeterminate:hover { filter: brightness(1.08); }
        /* focus: a lighter border instead of an outline ring around the box */
        input[type="checkbox"]:not(.switch input):focus,
        input[type="checkbox"]:not(.switch input):focus-visible { outline: none; }
        input[type="checkbox"]:not(.switch input):focus-visible { border-color: #86efac; }
        input[type="checkbox"]:not(.switch input):disabled { opacity: 0.45; cursor: not-allowed; }
"##;

pub const COMMON_JS: &str = r##"
async function apiFetch(path, options = {}) {
            const res = await fetch(path, {
                ...options,
                headers: { 'Authorization': 'Bearer ' + (token === 'cookie' ? '' : token), ...options.headers }
            });
            if (res.status === 401) {
                localStorage.removeItem('token');
                localStorage.removeItem('username');
                localStorage.removeItem('permission');
                window.location.href = '/';
            }
            return res;
        }

async function logout() {
            try { await fetch('/logout', {method: 'POST'}); } catch (e) {}
            localStorage.removeItem('token');
            localStorage.removeItem('username');
            localStorage.removeItem('permission');
            window.location.href = '/';
        }

function closeMobileMenu() {
            document.getElementById('mobileMenuOverlay').classList.remove('active');
            document.getElementById('mobileMenuDropdown').classList.remove('active');
        }

function toggleMobileMenu() {
            const overlay = document.getElementById('mobileMenuOverlay');
            const dropdown = document.getElementById('mobileMenuDropdown');
            const isActive = dropdown.classList.contains('active');
            if (isActive) {
                closeMobileMenu();
            } else {
                overlay.classList.add('active');
                dropdown.classList.add('active');
                renderMobileServers();
            }
        }

function roleLabel(role) {
            const r = (role || 'viewer').toLowerCase();
            return r.charAt(0).toUpperCase() + r.slice(1);
        }

        // Loads /avatars/<user> into `imgEl`; falls back to the letter span
        // when the user has no picture (the endpoint 404s).
        function setAvatarImage(imgEl, username) {
            if (!imgEl) return;
            imgEl.style.display = 'none';
            const probe = new Image();
            probe.onload = () => {
                imgEl.src = probe.src;
                imgEl.style.display = 'block';
                const letter = imgEl.parentElement && imgEl.parentElement.querySelector('span');
                if (letter) letter.style.display = 'none';
            };
            probe.onerror = () => { imgEl.style.display = 'none'; };
            probe.src = '/avatars/' + encodeURIComponent(username) + '?v=' + Date.now();
        }

        function initUserBar() {
            const uname = localStorage.getItem('username') || 'Admin';
            const role = localStorage.getItem('permission') || 'viewer';
            const letterEl = document.getElementById('userAvatarLetter');
            if (letterEl) letterEl.textContent = uname.charAt(0).toUpperCase();
            setAvatarImage(document.getElementById('userAvatarImg'), uname);
            const nm = document.getElementById('userName');
            if (nm) nm.textContent = uname;
            const rl = document.getElementById('userRole');
            if (rl) rl.textContent = roleLabel(role);
            const wb = document.getElementById('welcomeUser');
            if (wb) wb.textContent = uname;
        }

        function openProfileSettings() {
            const m = document.getElementById('userMenu');
            if (m) m.remove();
            if (document.getElementById('section-settings') && typeof showSection === 'function') {
                showSection('settings');
                if (typeof switchSettingsTab === 'function') switchSettingsTab('profile');
                if (typeof loadProfile === 'function') loadProfile();
                window.location.hash = 'settings';
            } else {
                window.location.href = '/dashboard#settings';
            }
        }

        function toggleUserMenu() {
            const existing = document.getElementById('userMenu');
            if (existing) { existing.remove(); return; }
            const uname = localStorage.getItem('username') || 'Admin';
            const role = localStorage.getItem('permission') || 'viewer';
            const menu = document.createElement('div');
            menu.id = 'userMenu';
            menu.style.cssText = 'position:fixed;top:58px;right:1rem;z-index:1002;background:var(--bg-card);border:1px solid var(--border);border-radius:8px;min-width:230px;box-shadow:0 12px 32px rgba(0,0,0,0.45);padding:0.75rem;';
            menu.innerHTML =
                '<div style="display:flex;align-items:center;gap:0.6rem;padding:0.25rem 0.25rem 0.6rem;border-bottom:1px solid var(--border);margin-bottom:0.5rem;">' +
                '<div class="user-avatar" style="width:34px;height:34px;flex:none;background:var(--accent-green);color:#000;">' +
                '<span>' + escapeHtml(uname.charAt(0).toUpperCase()) + '</span>' +
                '<img id="userMenuAvatar" alt="" style="display:none;width:100%;height:100%;object-fit:cover;border-radius:50%;"></div>' +
                '<div><div style="font-weight:600;font-size:0.9rem;">' + escapeHtml(uname) + '</div>' +
                '<div style="color:var(--text-muted);font-size:0.75rem;">' + escapeHtml(roleLabel(role)) + '</div></div></div>' +
                '<button class="user-menu-item" onclick="openProfileSettings()">' +
                '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="16" height="16"><circle cx="12" cy="8" r="4"/><path d="M4 21v-1a6 6 0 0 1 6-6h4a6 6 0 0 1 6 6v1"/></svg>Profile settings</button>' +
                '<button class="user-menu-item" style="color:var(--accent-red);" onclick="logout()">' +
                '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="16" height="16"><path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><polyline points="16 17 21 12 16 7"/><line x1="21" y1="12" x2="9" y2="12"/></svg>Log out</button>';
            document.body.appendChild(menu);
            setAvatarImage(document.getElementById('userMenuAvatar'), uname);
            const onDoc = (e) => {
                if (!menu.contains(e.target) && !(e.target.closest && e.target.closest('.user-profile'))) {
                    menu.remove();
                    document.removeEventListener('click', onDoc);
                }
            };
            setTimeout(() => document.addEventListener('click', onDoc), 0);
        }

        if (document.readyState === 'loading') {
            document.addEventListener('DOMContentLoaded', initUserBar);
        } else {
            initUserBar();
        }

function renderMobileServers() {
            const box = document.getElementById('mobileMenuServers');
            if (!box) return;
            const list = window._serversList || [];
            box.innerHTML = '';
            if (list.length === 0) {
                box.innerHTML = '<div class="mobile-servers-empty">No servers yet</div>';
                return;
            }
            list.forEach(s => {
                const div = document.createElement('div');
                div.className = 'server-item mobile-server-item';
                const st = s.status.toLowerCase();
                div.onclick = () => { window.location.href = '/server/' + s.id; };
                div.innerHTML = '<div class="server-dot ' + st + '"></div><div class="server-info"><div class="server-name">' + escapeHtml(s.name) + '</div><div class="server-status ' + st + '">' + escapeHtml(s.status) + '</div></div>';
                box.appendChild(div);
            });
        }

function escapeHtml(v) {
            return String(v === null || v === undefined ? '' : v)
                .replace(/&/g, '&amp;')
                .replace(/</g, '&lt;')
                .replace(/>/g, '&gt;')
                .replace(/"/g, '&quot;')
                .replace(/'/g, '&#39;');
        }

        /// For a value placed inside onclick="fn('...')" - must satisfy BOTH the
        /// HTML attribute grammar and the JS string grammar.
        function escapeJsAttr(v) {
            return String(v === null || v === undefined ? '' : v)
                .replace(/\\/g, '\\\\')
                .replace(/'/g, "\\'")
                .replace(/"/g, '&quot;')
                .replace(/&/g, '&amp;')
                .replace(/</g, '&lt;')
                .replace(/>/g, '&gt;')
                .replace(/\r?\n/g, '\\n');
        }

        "##;

pub const HTML_DASHBOARD: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Minepanel - Minecraft Server Manager</title>
    <style>
        * { margin: 0; padding: 0; box-sizing: border-box; }

        :root {
            --bg: #1c1c1c;
            --bg-dark: #171717;
            --bg-hover: #2c2c2c;
            --bg-card: #222222;
            --border: #383838;
            --text: #f8fafc;
            --text-muted: #9b9b9b;
            --accent-green: #22c55e;
            --accent-blue: #3b82f6;
            --accent-yellow: #fbbf24;
            --accent-red: #ef4444;
            --accent-purple: #a855f7;
        }
        /* ---- Scrollbars (up/down) ---- */
        ::-webkit-scrollbar { width: 10px; height: 10px; }
        ::-webkit-scrollbar-track { background: transparent; }
        ::-webkit-scrollbar-thumb {
            background: var(--border);
            border-radius: 6px;
            border: 2px solid transparent;
            background-clip: padding-box;
        }
        ::-webkit-scrollbar-thumb:hover { background: #4a4a4a; background-clip: padding-box; }
        ::-webkit-scrollbar-corner { background: transparent; }
        html { scrollbar-width: thin; scrollbar-color: var(--border) transparent; }
        .terminal-body::-webkit-scrollbar-track { background: #0a0a0a; }
        .terminal-body::-webkit-scrollbar-thumb { background: #383838; }
        .terminal-body::-webkit-scrollbar-thumb:hover { background: #4a4a4a; }
        .terminal-body { scrollbar-color: #383838 #0a0a0a; }


        body {
            touch-action: manipulation;
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            background: var(--bg-dark);
            color: var(--text);
            overflow-x: hidden;
        }

        /* Top bar */
        .top-bar {
            background: var(--bg-card);
            border-bottom: 1px solid var(--border);
            padding: 0.75rem 1.5rem;
            display: flex;
            align-items: center;
            justify-content: space-between;
            position: fixed;
            top: 0;
            left: 0;
            right: 0;
            height: 60px;
            z-index: 100;
        }

        .top-bar-left {
            display: flex;
            align-items: center;
            gap: 0.75rem;
        }

        .top-bar h1 {
            font-size: 1.25rem;
            font-weight: 700;
            color: var(--text);
            background: var(--text);
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            background-clip: text;
        }

        .top-bar-right {
            display: flex;
            align-items: center;
            gap: 1.5rem;
        }

        .system-active {
            display: flex;
            align-items: center;
            gap: 0.5rem;
            color: var(--text-muted);
            font-size: 0.85rem;
        }

        .system-active span {
            width: 7px;
            height: 7px;
            background: var(--accent-green);
            border-radius: 50%;
            box-shadow: 0 0 8px var(--accent-green);
        }

        .user-profile {
            display: flex;
            align-items: center;
            gap: 0.5rem;
            cursor: pointer;
        }

        .user-avatar {
            width: 32px;
            height: 32px;
            border-radius: 50%;
            background: var(--accent-green);
            color: #000;
            display: flex;
            align-items: center;
            justify-content: center;
            font-weight: 700;
            font-size: 0.85rem;
        }

        .user-info {
            text-align: right;
        }

        .user-name {
            font-size: 0.85rem;
            color: var(--text);
        }

        .user-role {
            font-size: 0.75rem;
            color: var(--text-muted);
        }

        /* Main layout */
        /* Fixed sidebar - full height */
        .sidebar {
            position: fixed;
            top: 0;
            left: 0;
            bottom: 0;
            width: 260px;
            background: var(--bg-dark);
            border-right: 1px solid var(--border);
            overflow-y: auto;
            padding-top: 60px;
            z-index: 50;
        }

        .sidebar-section {
            padding: 1rem;
        }

        .sidebar-section h2 {
            font-size: 0.7rem;
            color: var(--text-muted);
            text-transform: uppercase;
            letter-spacing: 0.08em;
            margin-bottom: 0.75rem;
            font-weight: 600;
        }

        .nav-item {
            display: flex;
            align-items: center;
            gap: 0.5rem;
            padding: 0.5rem 0.6rem;
            border-radius: 6px;
            cursor: pointer;
            color: var(--text-muted);
            font-size: 0.8rem;
            margin-bottom: 0.2rem;
            transition: all 0.2s;
            white-space: nowrap;
            overflow: hidden;
            text-overflow: ellipsis;
        }

        .nav-item:hover {
            background: var(--bg-card);
            color: var(--text);
        }

        .nav-item.active {
            background: rgba(74, 222, 128, 0.1);
            color: var(--accent-green);
            border-left: 3px solid var(--accent-green);
        }

        .nav-item svg {
            width: 14px;
            height: 14px;
            flex-shrink: 0;
        }

        .servers-section {
            margin-top: 0.5rem;
        }

        .servers-header {
            display: flex;
            flex-direction: column;
            align-items: flex-start;
            gap: 0.75rem;
            margin-bottom: 0.5rem;
        }

        .servers-header-top {
            display: flex;
            align-items: center;
            justify-content: space-between;
            width: 100%;
        }

        .servers-header h2 {
            font-size: 0.7rem;
            color: var(--text-muted);
            text-transform: uppercase;
            letter-spacing: 0.08em;
            font-weight: 600;
            margin: 0;
        }

        .refresh-btn {
            background: none;
            border: none;
            color: var(--text-muted);
            cursor: pointer;
            font-size: 1rem;
            padding: 0.25rem;
            display: flex;
            align-items: center;
            justify-content: center;
            transition: color 0.2s;
        }

        .refresh-btn:hover {
            color: var(--accent-green);
        }

        .add-server-btn {
            display: flex;
            align-items: center;
            justify-content: center;
            gap: 0.5rem;
            background: var(--accent-green);
            color: #000;
            border: none;
            border-radius: 6px;
            padding: 0.5rem 1rem;
            font-size: 0.8rem;
            font-weight: 600;
            cursor: pointer;
            transition: background 0.2s;
            min-height: 40px;
            width: 100%;
        }

        .add-server-btn:hover {
            background: #3fcf70;
        }

        .add-server-btn svg {
            width: 16px;
            height: 16px;
        }

        .server-item {
            display: flex;
            align-items: center;
            gap: 0.5rem;
            padding: 0.5rem 0.75rem;
            border-radius: 6px;
            cursor: pointer;
            margin-bottom: 0.25rem;
            transition: all 0.2s;
        }

        .server-item:hover {
            background: var(--bg-card);
        }

        .server-item.active {
            background: rgba(74, 222, 128, 0.1);
            border-left: 3px solid var(--accent-green);
        }

        .server-item .server-icon {
            width: 28px;
            height: 28px;
            flex-shrink: 0;
            filter: drop-shadow(0 0 4px rgba(34, 197, 94, 0.3));
        }

        .server-info {
            flex: 1;
        }

        .server-name {
            font-size: 0.8rem;
            color: var(--text);
            font-weight: 500;
            white-space: nowrap;
            overflow: hidden;
            text-overflow: ellipsis;
        }

        .server-status {
            font-size: 0.7rem;
            padding: 0.15rem 0.5rem;
            border-radius: 4px;
            font-weight: 600;
        }

        .server-status.online, .server-status.running {
            background: rgba(34, 197, 94, 0.15);
            color: var(--accent-green);
        }

        .server-status.stopped {
            background: rgba(100, 116, 139, 0.15);
            color: #9b9b9b;
        }

        .server-dot {
            width: 6px;
            height: 6px;
            border-radius: 50%;
            flex-shrink: 0;
        }

        .server-dot.online, .server-dot.running { background: var(--accent-green); box-shadow: 0 0 6px var(--accent-green); }
        .server-dot.stopped { background: #9b9b9b; }

        .servers-grid {
            display: grid;
            grid-template-columns: repeat(auto-fill, minmax(330px, 1fr));
            gap: 1rem;
        }
        .servers-empty {
            grid-column: 1 / -1;
            text-align: center;
            color: var(--text-muted);
            padding: 3rem 1rem;
            background: var(--bg-card);
            border: 1px dashed var(--border);
            border-radius: 12px;
            line-height: 1.6;
        }
        .server-card-item {
            background: var(--bg-card);
            border: 1px solid var(--border);
            border-radius: 12px;
            padding: 1rem;
            display: flex;
            flex-direction: column;
            gap: 0.75rem;
            transition: border-color 0.2s, transform 0.2s;
        }
        .server-card-item:hover { border-color: var(--accent-green); }
        .sc-head { display: flex; align-items: flex-start; gap: 0.6rem; }
        .sc-head input[type="checkbox"] { margin-top: 0.3rem; }
        .sc-head-main { flex: 1; min-width: 0; }
        .sc-title { display: flex; align-items: center; gap: 0.5rem; flex-wrap: wrap; }
        .sc-name { font-size: 1.05rem; font-weight: 600; color: var(--text); }
        .sc-sub { color: var(--text-muted); font-size: 0.8rem; margin-top: 0.2rem; }
        .sc-stats { display: grid; grid-template-columns: repeat(4, 1fr); gap: 0.5rem; }
        .sc-stat { background: var(--bg-dark); border: 1px solid var(--border); border-radius: 8px; padding: 0.5rem 0.35rem; text-align: center; }
        .sc-label { display: block; font-size: 0.6rem; text-transform: uppercase; letter-spacing: 0.04em; color: var(--text-muted); }
        .sc-value { display: block; font-size: 0.85rem; font-weight: 600; margin-top: 0.25rem; color: var(--text); }
        .sc-bar { height: 4px; background: var(--border); border-radius: 2px; margin-top: 0.35rem; overflow: hidden; }
        .sc-bar > div { height: 100%; width: 0%; background: var(--accent-green); transition: width 0.4s; }
        .sc-actions { display: flex; gap: 0.5rem; align-items: center; flex-wrap: wrap; }

        @media (max-width: 768px) {
            .servers-grid { grid-template-columns: 1fr; }
            .sc-stats { grid-template-columns: repeat(2, 1fr); }
        }

        .sidebar-footer {
            padding: 1rem;
            border-top: 1px solid var(--border);
        }

        .user-card {
            display: flex;
            align-items: center;
            gap: 0.5rem;
            padding: 0.5rem;
            background: var(--bg-card);
            border-radius: 6px;
            margin-bottom: 0.75rem;
        }

        .user-card .user-avatar {
            width: 24px;
            height: 24px;
            font-size: 0.75rem;
        }

        .user-card .user-name {
            font-size: 0.75rem;
        }

        .user-card .user-role {
            font-size: 0.65rem;
        }

        .bottom-actions {
            display: flex;
            gap: 0.5rem;
        }

        .bottom-actions button {
            flex: 1;
            padding: 0.5rem;
            background: transparent;
            border: 1px solid var(--border);
            border-radius: 4px;
            color: var(--text-muted);
            font-size: 0.7rem;
            cursor: pointer;
        }

        .bottom-actions button:hover {
            background: var(--bg-card);
            color: var(--text);
        }/* Main content */
        .main-content {
            margin-left: 260px;
            padding: 2rem;
            padding-top: 75px; /* 60px top bar + 15px */
            min-height: 100vh;
            background: var(--bg-dark);
            overflow-y: auto;
            position: relative;
        }

        .main-content {
            background:
                
                
                var(--bg-dark);
        }
        .main-content::before {
            content: none;
            display: none;
        }

        .page-header {
            margin-bottom: 2rem;
        }

        .page-header h1 {
            font-size: 2rem;
            font-weight: 800;
            display: flex;
            align-items: center;
            gap: 0.75rem;
            margin-bottom: 0.5rem;
            text-shadow: 0 0 10px rgba(34, 197, 94, 0.2);
        }

        .page-header h1 .grass-block {
            width: 32px;
            height: 32px;
            flex-shrink: 0;
        }

        .welcome-msg {
            color: var(--text-muted);
            font-size: 0.95rem;
        }

        .welcome-msg span {
            color: var(--accent-green);
            font-weight: 600;
        }

        /* Quick Stats */
        .quick-stats {
            margin-bottom: 2rem;
        }

        .quick-stats h2 {
            font-size: 1.1rem;
            font-weight: 600;
            margin-bottom: 1rem;
            color: var(--text);
        }

        .stats-grid {
            display: grid;
            grid-template-columns: repeat(3, 1fr);
            gap: 1rem;
        }

        .stat-card {
            background: var(--bg-card);
            border: 1px solid var(--border);
            border-radius: 12px;
            padding: 1.25rem;
            display: flex;
            align-items: center;
            justify-content: space-between;
            transition: all 0.2s;
        }

        .stat-card:hover {
            border-color: var(--border);
            transform: translateY(-2px);
            box-shadow: 0 10px 25px rgba(0,0,0,0.3);
        }

        .stat-card.total { border-color: rgba(59, 130, 246, 0.3); }
        .stat-card.running { border-color: rgba(34, 197, 94, 0.3); }
        .stat-card.stopped { border-color: rgba(251, 191, 36, 0.3); }

        .stat-info {
            flex: 1;
        }

        .stat-label {
            font-size: 0.8rem;
            color: var(--text-muted);
            margin-bottom: 0.25rem;
        }

        .stat-value {
            font-size: 2rem;
            font-weight: 800;
            color: var(--text);
        }

        .stat-value.total { color: var(--accent-blue); }
        .stat-value.running { color: var(--accent-green); }
        .stat-value.stopped { color: var(--accent-yellow); }

        .stat-icon {
            width: 40px;
            height: 40px;
            border-radius: 8px;
            display: flex;
            align-items: center;
            justify-content: center;
            flex-shrink: 0;
            margin-left: 1rem;
        }

        .stat-icon.total { background: rgba(59, 130, 246, 0.15); color: var(--accent-blue); }
        .stat-icon.running { background: rgba(34, 197, 94, 0.15); color: var(--accent-green); }
        .stat-icon.stopped { background: rgba(251, 191, 36, 0.15); color: var(--accent-yellow); }

        /* System Status */
        .system-status {
            margin-bottom: 2rem;
        }

        .system-status h2 {
            font-size: 1.1rem;
            font-weight: 600;
            margin-bottom: 1rem;
            color: var(--text);
        }

        .health-card {
            background: var(--bg-card);
            border: 1px solid var(--border);
            border-radius: 12px;
            padding: 1.5rem;
            display: flex;
            justify-content: space-between;
            align-items: flex-start;
        }

        .health-left {
            flex: 1;
        }

        .health-header {
            display: flex;
            align-items: center;
            gap: 0.5rem;
            margin-bottom: 1.5rem;
        }

        .health-header h3 {
            font-size: 1rem;
            font-weight: 600;
            color: var(--text);
        }

        .health-badge {
            margin-left: auto;
            padding: 0.25rem 0.75rem;
            background: rgba(34, 197, 94, 0.15);
            color: var(--accent-green);
            border-radius: 4px;
            font-size: 0.75rem;
            font-weight: 600;
        }

        .health-row {
            display: grid;
            grid-template-columns: 90px 1fr 60px 140px;
            align-items: center;
            gap: 1rem;
            padding: 0.75rem;
        }
        .health-details {
            text-align: right;
        }

        .health-label {
            width: 120px;
            font-size: 0.85rem;
            color: var(--text-muted);
        }

        .health-bar-container {
            flex: 1;
            height: 6px;
            background: rgba(255,255,255,0.05);
            border-radius: 3px;
            overflow: hidden;
        }

        .health-bar {
            height: 100%;
            border-radius: 3px;
        }

        .health-bar.cpu { background: var(--accent-blue); box-shadow: 0 0 8px rgba(59, 130, 246, 0.4); }
        .health-bar.memory { background: var(--accent-green); box-shadow: 0 0 8px rgba(34, 197, 94, 0.4); }
        .health-bar.disk { background: var(--accent-purple); box-shadow: 0 0 8px rgba(168, 85, 247, 0.4); }

        .health-value {
            font-size: 0.85rem;
            font-weight: 600;
            white-space: nowrap;
        }

        .health-value.cpu { color: var(--accent-blue); }
        .health-value.memory { color: var(--accent-green); }
        .health-value.disk { color: var(--accent-purple); }

        .health-details {
            font-size: 0.75rem;
            color: var(--text-muted);
            margin-top: 0.25rem;
        }

        /* Quick Actions */
        .quick-actions {
            margin-bottom: 2rem;
        }

        .quick-actions h2 {
            font-size: 1.1rem;
            font-weight: 600;
            margin-bottom: 1rem;
            color: var(--text);
        }

        .actions-grid {
            display: grid;
            grid-template-columns: repeat(2, 1fr);
            gap: 1rem;
        }

        .action-card {
            background: var(--bg-card);
            border: 1px solid var(--border);
            border-radius: 12px;
            padding: 1.25rem;
            display: flex;
            align-items: center;
            gap: 1rem;
            cursor: pointer;
            transition: all 0.2s;
        }

        .action-card:hover {
            border-color: var(--border);
            transform: translateY(-2px);
            box-shadow: 0 10px 25px rgba(0,0,0,0.3);
        }

        .action-card.create { border-color: rgba(34, 197, 94, 0.3); }
        .action-card.view { border-color: rgba(59, 130, 246, 0.3); }

        .action-icon {
            width: 40px;
            height: 40px;
            border-radius: 8px;
            display: flex;
            align-items: center;
            justify-content: center;
            flex-shrink: 0;
        }

        .action-icon.create { background: rgba(34, 197, 94, 0.15); color: var(--accent-green); }
        .action-icon.view { background: rgba(59, 130, 246, 0.15); color: var(--accent-blue); }

        .action-info h3 {
            font-size: 0.95rem;
            font-weight: 600;
            color: var(--text);
            margin-bottom: 0.25rem;
        }

        .action-info p {
            font-size: 0.8rem;
            color: var(--text-muted);
        }

        .action-arrow {
            margin-left: auto;
            color: var(--text-muted);
            font-size: 1.2rem;
        }

        .recent-activity { display: none !important; } /* Recent Activity (hidden) */
        .recent-activity {
            margin-bottom: 2rem;
        }

        .recent-activity h2 {
            font-size: 1.1rem;
            font-weight: 600;
            margin-bottom: 1rem;
            color: var(--text);
        }

        .activity-list {
            background: var(--bg-card);
            border: 1px solid var(--border);
            border-radius: 12px;
            overflow: hidden;
        }

        .activity-item {
            display: flex;
            align-items: center;
            gap: 1rem;
            padding: 1rem;
            border-bottom: 1px solid rgba(255,255,255,0.03);
        }

        .activity-item:last-child {
            border-bottom: none;
        }

        .activity-icon {
            width: 32px;
            height: 32px;
            border-radius: 6px;
            background: rgba(34, 197, 94, 0.1);
            color: var(--accent-green);
            display: flex;
            align-items: center;
            justify-content: center;
            flex-shrink: 0;
        }

        .activity-content {
            flex: 1;
        }

        .activity-title {
            font-size: 0.85rem;
            color: var(--text);
            font-weight: 500;
            margin-bottom: 0.25rem;
        }

        .activity-time {
            font-size: 0.75rem;
            color: var(--text-muted);
        }

        .activity-arrow {
            color: var(--text-muted);
            font-size: 0.8rem;
        }

        /* Buttons */
        .btn {
            padding: 0.5rem 1rem;
            border-radius: 6px;
            font-family: inherit;
            font-size: 0.85rem;
            font-weight: 500;
            cursor: pointer;
            border: none;
            transition: all 0.2s;
        }

        .btn-primary {
            background: var(--accent-green);
            color: #000;
        }

        .btn-primary:hover {
            background: #16a34a;
        }

        .btn-secondary {
            background: rgba(34, 197, 94, 0.1);
            color: var(--accent-green);
            border: 1px solid rgba(34, 197, 94, 0.3);
        }

        .btn-secondary:hover {
            background: rgba(34, 197, 94, 0.2);
            border-color: var(--accent-green);
        }

        __COMMON_CSS__
        tbody tr:hover {
            background: rgba(34, 197, 94, 0.04);
        }

        .btn-danger {
            background: rgba(220, 38, 38, 0.1);
            color: #ef4444;
            border: 1px solid rgba(220, 38, 38, 0.3);
        }

        .btn-danger:hover {
            background: rgba(220, 38, 38, 0.2);
            border-color: #ef4444;
        }

        .btn-sm {
            padding: 0.35rem 0.75rem;
            font-size: 0.8rem;
        }

        /* Mobile dropdown menu button (in top bar) */
        .mobile-menu-btn {
            display: none;
            background: none;
            border: none;
            color: var(--text);
            font-size: 1.5rem;
            cursor: pointer;
            padding: 0.25rem 0.5rem;
            margin-right: 0.5rem;
            -webkit-tap-highlight-color: transparent;
            line-height: 1;
        }
        .health-grid { flex: 1; width: 100%; }
        .health-label { width: auto; }
        .health-row { padding: 0.6rem 0; }
        .health-details { margin-top: 0; white-space: nowrap; }
        .system-status { margin-bottom: 2rem; }
        .actions-grid { margin-bottom: 2rem; }

        @media (max-width: 768px) {
            .mobile-menu-btn { display: block; }
        }

        .mobile-menu-overlay {
            display: none;
            position: fixed !important;
            top: 60px;
            left: 0;
            width: 100%;
            height: calc(100% - 60px);
            background: rgba(0,0,0,0.5);
            z-index: 199;
        }

        .mobile-menu-overlay.active {
            display: block;
        }

        .mobile-menu-dropdown {
            display: none;
            position: fixed;
            top: 60px;
            left: 0;
            right: 0;
            background: var(--bg-card);
            border: 1px solid var(--border);
            border-top: none;
            border-radius: 0 0 10px 10px;
            padding: 0.4rem;
            z-index: 201;
            min-width: auto;
            max-height: 65vh;
            overflow-y: auto;
            box-shadow: 0 8px 24px rgba(0,0,0,0.5);
            -webkit-overflow-scrolling: touch;
        }

        .mobile-menu-dropdown.active {
            display: block;
        }

        .mobile-menu-item {
            display: flex;
            align-items: center;
            gap: 0.5rem;
            padding: 0.6rem 0.75rem;
            border-radius: 6px;
            cursor: pointer;
            color: var(--text);
            font-size: 0.85rem;
            transition: background 0.2s;
            -webkit-tap-highlight-color: transparent;
            min-height: 40px;
        }

        .mobile-menu-item:hover, .mobile-menu-item:active {
            background: rgba(34, 197, 94, 0.1);
        }

        .mobile-menu-item.active {
            background: rgba(34, 197, 94, 0.15);
            color: var(--accent-green);
        }

        .mobile-server-item {
            display: flex; align-items: center; gap: 0.6rem;
            padding: 0.55rem 0.7rem; border-radius: 8px; cursor: pointer;
            transition: background 0.2s;
        }

        .settings-layout { display: flex; gap: 1.25rem; align-items: stretch; max-width: 100%; }
        .settings-side { width: 220px; flex-shrink: 0; display: flex; flex-direction: column; gap: 0.35rem; position: sticky; top: 80px; height: calc(100vh - 100px); max-height: calc(100vh - 100px); overflow-y: auto; padding: 0.25rem 1rem 0.25rem 0.25rem; border-right: 1px solid var(--border); }
        .settings-body { flex: 1; min-width: 0; max-width: 100%; }
        .settings-nav-item { display: flex; align-items: center; gap: 0.6rem; width: 100%; padding: 0.7rem 0.9rem; background: transparent; border: 1px solid transparent; border-radius: 8px; color: var(--text-muted); font-size: 0.9rem; text-align: left; cursor: pointer; transition: all 0.2s; }
        .settings-nav-item:hover { color: var(--text); background: rgba(148, 163, 184, 0.12); }
        .settings-nav-item.active { color: #fff; background: #2b3648; border-color: var(--border); }
        @media (max-width: 768px) {
            .settings-layout { flex-direction: column; gap: 0.75rem; }
            .settings-side { width: 100%; flex-direction: row; flex-wrap: nowrap; overflow-x: auto; overflow-y: hidden; position: static; top: auto; height: auto; max-height: none; padding: 0.25rem 0; border-right: none; }
            .settings-nav-item { width: auto; flex-shrink: 0; white-space: nowrap; }
        }
        .mobile-server-item:hover { background: rgba(34, 197, 94, 0.1); }
        .mobile-server-item .server-dot { width: 10px; height: 10px; }
        .mobile-server-item .server-dot.running { background: var(--accent-green); box-shadow: 0 0 8px var(--accent-green); }
        .mobile-server-item .server-dot.stopped { background: #9b9b9b; }
        .mobile-server-item .server-name { font-size: 0.9rem; }
        .mobile-server-item .server-status { font-size: 0.7rem; }
        .mobile-servers-empty { color: var(--text-muted); font-size: 0.8rem; padding: 0.4rem 0.7rem; }

        .mobile-menu-item svg {
            width: 18px;
            height: 18px;
            flex-shrink: 0;
        }

        .mobile-menu-divider {
            height: 1px;
            background: var(--border);
            margin: 0.35rem 0;
        }

        .mobile-menu-section {
            padding: 0.4rem 0.75rem 0.2rem;
            font-size: 0.65rem;
            color: var(--text-muted);
            text-transform: uppercase;
            letter-spacing: 0.08em;
            font-weight: 600;
        }

        /* Modal overlay */
        .modal-overlay {
            display: none;
            position: fixed;
            top: 0;
            left: 0;
            right: 0;
            bottom: 0;
            background: rgba(0, 0, 0, 0.7);
            z-index: 1000;
            align-items: center;
            justify-content: center;
        }

        .modal-overlay.active {
            display: flex;
        }

        .modal-content {
            background: var(--bg-card);
            border: 1px solid var(--border);
            border-radius: 12px;
            width: 90%;
            max-width: 800px;
            max-height: 80vh;
            display: flex;
            flex-direction: column;
            box-shadow: 0 20px 60px rgba(0, 0, 0, 0.5);
        }

        .modal-header {
            display: flex;
            justify-content: space-between;
            align-items: center;
            padding: 1rem 1.5rem;
            border-bottom: 1px solid var(--border);
        }

        .modal-header h3 {
            margin: 0;
            font-size: 1.1rem;
        }

        .modal-close {
            background: none;
            border: none;
            color: var(--text-muted);
            font-size: 1.5rem;
            cursor: pointer;
            padding: 0;
            line-height: 1;
        }

        .modal-close:hover {
            color: var(--text);
        }

        .modal-body {
            padding: 1.5rem;
            flex: 1;
            overflow: auto;
        }

        .modal-footer {
            padding: 1rem 1.5rem;
            border-top: 1px solid var(--border);
            display: flex;
            justify-content: flex-end;
            gap: 0.5rem;
        }

        /* File list item */
        .file-item {
            display: grid;
            grid-template-columns: 1fr auto;
            align-items: center;
            gap: 1rem;
            padding: 0.75rem 1rem;
            border-radius: 8px;
            margin-bottom: 0.35rem;
            background: var(--bg-card);
            border: 1px solid var(--border);
            transition: all 0.15s;
        }

        .file-item:hover {
            background: var(--bg-hover);
            border-color: var(--accent-green);
        }

        .file-item-info {
            display: flex;
            align-items: center;
            gap: 0.75rem;
            flex: 1;
            min-width: 0;
        }

        .file-item-name {
            font-size: 0.9rem;
            white-space: nowrap;
            overflow: hidden;
            text-overflow: ellipsis;
            color: var(--text);
        }

        .file-item-actions {
            display: flex;
            gap: 0.5rem;
            flex-shrink: 0;
            margin-left: auto;
            padding-left: 1rem;
        }

        .breadcrumb {
            display: flex;
            align-items: center;
            gap: 0.5rem;
            margin-bottom: 1rem;
            font-size: 0.85rem;
            color: var(--text-muted);
        }

        .breadcrumb span {
            cursor: pointer;
        }

        .breadcrumb span:hover {
            color: var(--accent-green);
        }

        .breadcrumb .sep {
            color: var(--text-muted);
            cursor: default;
        }

        /* Responsive */
        @media (max-width: 768px) {
            .main-layout { flex-direction: column; height: auto; min-height: calc(100vh - 60px); }
            .sidebar { display: none; }
            .mobile-menu-btn { display: flex; }
            .main-content { margin-left: 0; padding-bottom: 5rem; }

            .sidebar-section { padding: 0.25rem; flex-shrink: 0; }
            .sidebar-section h2 { display: none; }
            .nav-item { padding: 0.5rem; font-size: 0.7rem; flex-direction: column; gap: 0.2rem; min-width: 60px; text-align: center; }
            .nav-item svg { margin: 0; }
            .servers-section { flex-shrink: 0; min-width: 200px; }
            .sidebar-footer { display: none; }
            .main-content { margin-left: 0; padding: 1rem; padding-top: 75px; padding-bottom: 80px; }
            .stats-grid { grid-template-columns: 1fr; }
            .actions-grid { grid-template-columns: 1fr; }
            .health-row { grid-template-columns: 70px 1fr 55px; }
            .health-details { grid-column: 1 / -1; text-align: left; }
            .top-bar { padding: 0.5rem 1rem; border-bottom: none; }
            .top-bar-right { gap: 0.5rem; }
            .user-info { display: none; }
            .server-card { padding: 1rem; }
        }

        @media (max-width: 480px) {
            .top-bar-left h1 { font-size: 1rem; }
            .stat-card { padding: 0.75rem; }
            .stat-value { font-size: 1.2rem; }
            .server-name { font-size: 0.9rem; }
        }

        /* Mobile improvements */
        @media (max-width: 768px) {
            /* Touch-friendly targets */
            button, .btn, .nav-item, .refresh-btn, .add-server-btn {
                min-height: 44px;
                -webkit-tap-highlight-color: rgba(34, 197, 94, 0.2);
            }
            input, select, textarea {
                font-size: 16px; /* Prevent iOS zoom */
                min-height: 44px;
                padding: 0.75rem;
            }
            /* Modal full-screen on mobile */
            .modal-overlay { padding: 0; align-items: stretch; }
            .modal-content {
                width: 100%;
                max-width: 100%;
                max-height: 100vh;
                border-radius: 0;
                margin: 0;
            }
            .modal-header { padding: 0.75rem 1rem; }
            .modal-body { padding: 1rem; }
            .modal-footer { padding: 0.75rem 1rem; flex-wrap: wrap; }
            .modal-footer button { flex: 1; min-width: 120px; }
            /* Better scrolling */
            .modal-body, .main-content, .sidebar {
                -webkit-overflow-scrolling: touch;
            }
            /* Table horizontal scroll */
            table { display: block; overflow-x: auto; -webkit-overflow-scrolling: touch; }
            /* Larger close button */
            .modal-close { font-size: 2rem; padding: 0.5rem; min-width: 44px; min-height: 44px; }
            /* Better spacing */
            .main-content { padding: 0.75rem; padding-top: 75px; padding-bottom: 80px; }
            .dashboard-section { margin-bottom: 1rem; }
            .section-header { flex-wrap: wrap; gap: 0.5rem; }
            .section-header h2 { font-size: 1rem; }
            /* Form improvements */
            .form-group { margin-bottom: 0.75rem; }
            .form-group label { font-size: 0.85rem; margin-bottom: 0.25rem; display: block; }
            /* Card improvements */
            .server-card { padding: 0.75rem; }
            .stat-card { padding: 0.75rem; }
            /* Bottom nav improvements */
            .sidebar { height: 60px; }
            .nav-item { min-width: 50px; font-size: 0.65rem; padding: 0.4rem 0.25rem; }
            .servers-section { min-width: 150px; }
            /* Progress modal */
            #progressModal > div { width: 95%; max-width: 95%; padding: 1.5rem; }
        }

        @media (max-width: 480px) {
            .top-bar { padding: 0.5rem 0.75rem; }
            .top-bar-left h1 { font-size: 0.9rem; }
            .top-bar-right { gap: 0.5rem; }
            .system-active { display: none; }
            .nav-item { min-width: 45px; font-size: 0.6rem; }
            .nav-item svg { width: 16px; height: 16px; }
            .main-content { padding: 0.5rem; padding-top: 75px; padding-bottom: 70px; }
            .modal-content { border-radius: 0; }
            .stat-value { font-size: 1.1rem; }
            .server-name { font-size: 0.85rem; }
            .btn { padding: 0.5rem 0.75rem; font-size: 0.8rem; }
        }
    </style>
</head>
<body>
    <div class="top-bar">
        <div class="top-bar-left">
            <button class="mobile-menu-btn" onclick="toggleMobileMenu()" aria-label="Menu">☰</button>
            
            <h1>Minepanel</h1>
        </div>
        <div class="top-bar-right">
            <div class="user-profile" id="userProfile" onclick="toggleUserMenu()">
                <div class="user-avatar" id="userAvatar"><span id="userAvatarLetter">A</span><img id="userAvatarImg" alt="" style="display:none;width:100%;height:100%;object-fit:cover;border-radius:50%;"></div>
                <div class="user-info">
                    <div class="user-name" id="userName">Admin</div>
                    <div class="user-role" id="userRole">Administrator</div>
                </div>
            </div>
        </div>
    </div>

    <!-- Sidebar (fixed, full height) -->
    <aside class="sidebar">
            <div class="sidebar-section">
                <h2>NAVIGATION</h2>
                <div class="nav-item active" onclick="showSection('dashboard')" id="nav-dashboard">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><polyline points="9 22 9 12 15 12 15 22"/></svg>
                    Dashboard
                </div>
                <div class="nav-item" onclick="showSection('servers')" id="nav-servers">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="2" width="20" height="20" rx="2"/><path d="M6 6h12M6 12h12M6 18h12"/></svg>
                    Servers
                </div>
                <div class="nav-item" onclick="showSection('settings')" id="nav-settings">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>
                    Settings
                </div>
            </div>
            <div class="sidebar-section">
                <div class="servers-header">
                    <div class="servers-header-top">
                        <h2>SERVERS</h2>
                        <button class="refresh-btn" onclick="loadServers()" title="Refresh">⟳</button>
                    </div>
                    <button class="add-server-btn" onclick="openCreateModal()">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>
                        <span>Create New Server</span>
                    </button>
                </div>
                <div id="sidebarServers">
                    <!-- Servers populated by JS -->
                </div>
            </div>
        </aside>

        <!-- Main Content -->
        <main class="main-content">
            <div id="message"></div>
                        <div id="section-dashboard" class="section" style="display:none;">
                <div class="page-header">
                    <h1>Dashboard</h1>
                    <p class="welcome-msg">Welcome back, <span id="welcomeUser">admin</span></p>
                </div>

                <div class="quick-stats">
                    <h2>Quick Stats</h2>
                    <div class="stats-grid">
                        <div class="stat-card total">
                            <div class="stat-info">
                                <div class="stat-label">Total Servers</div>
                                <div class="stat-value total" id="totalServers">0</div>
                            </div>
                            <div class="stat-icon total">
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="20" height="20"><rect x="2" y="3" width="20" height="5" rx="1"/><rect x="2" y="10" width="20" height="5" rx="1"/><rect x="2" y="17" width="20" height="5" rx="1"/></svg>
                            </div>
                        </div>
                        <div class="stat-card running">
                            <div class="stat-info">
                                <div class="stat-label">Running Servers</div>
                                <div class="stat-value running" id="runningServers">0</div>
                            </div>
                            <div class="stat-icon running">
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="20" height="20"><circle cx="12" cy="12" r="10"/><polyline points="10 8 16 12 10 16 10 8"/></svg>
                            </div>
                        </div>
                        <div class="stat-card stopped">
                            <div class="stat-info">
                                <div class="stat-label">Stopped Servers</div>
                                <div class="stat-value stopped" id="stoppedServers">0</div>
                            </div>
                            <div class="stat-icon stopped">
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="20" height="20"><circle cx="12" cy="12" r="10"/><rect x="9" y="9" width="6" height="6"/></svg>
                            </div>
                        </div>
                    </div>
                </div>

                <div class="system-status">
                    <h2>System Status</h2>
                    <div class="health-card">
                        <div class="health-grid">
                        <div class="health-row">
                            <div class="health-label">CPU</div>
                            <div class="health-bar-container">
                                <div class="health-bar cpu" id="cpuBar" style="width: 0%;"></div>
                            </div>
                            <div class="health-value cpu" id="cpuValue">0%</div>
                            <div class="health-details" id="cpuDetails">0 cores, load 0.00</div>
                        </div>
                        <div class="health-row">
                            <div class="health-label">Memory</div>
                            <div class="health-bar-container">
                                <div class="health-bar memory" id="memBar" style="width: 0%;"></div>
                            </div>
                            <div class="health-value memory" id="memValue">0%</div>
                            <div class="health-details" id="memDetails">0 GB / 0 GB</div>
                        </div>
                        <div class="health-row">
                            <div class="health-label">Disk</div>
                            <div class="health-bar-container">
                                <div class="health-bar disk" id="diskBar" style="width: 0%;"></div>
                            </div>
                            <div class="health-value disk" id="diskValue">0%</div>
                            <div class="health-details" id="diskDetails">0 GB / 0 GB</div>
                        </div>
                    </div>
                </div>
                </div>

                <div class="actions-grid">
                    <div class="action-card create" onclick="openCreateModal()">
                        <div class="action-icon create">
                            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="20" height="20"><circle cx="12" cy="12" r="10"/><line x1="12" y1="8" x2="12" y2="16"/><line x1="8" y1="12" x2="16" y2="12"/></svg>
                        </div>
                        <div class="action-info">
                            <h3>Create Server</h3>
                            <p>Create New Server</p>
                        </div>
                        <div class="action-arrow">→</div>
                    </div>
                    <div class="action-card view" onclick="showSection('servers')">
                        <div class="action-icon view">
                            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="20" height="20"><rect x="2" y="3" width="20" height="5" rx="1"/><rect x="2" y="10" width="20" height="5" rx="1"/><rect x="2" y="17" width="20" height="5" rx="1"/></svg>
                        </div>
                        <div class="action-info">
                            <h3>View All Servers</h3>
                            <p>Manage Server</p>
                        </div>
                        <div class="action-arrow">→</div>
                    </div>
                </div>

                <div class="recent-activity">
                    <h2>Recent Activity</h2>
                    <div class="activity-list">
                        <div class="activity-item">
                            <div class="activity-icon">
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="16" height="16"><line x1="18" y1="20" x2="18" y2="5"/><line x1="12" y1="20" x2="12" y2="4"/><line x1="6" y1="20" x2="6" y2="14"/></svg>
                            </div>
                            <div class="activity-content">
                                <div class="activity-title">Server "test" started</div>
                                <div class="activity-time">2 minutes ago</div>
                            </div>
                            <div class="activity-arrow">→</div>
                        </div>
                        <div class="activity-item">
                            <div class="activity-icon">
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="16" height="16"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/></svg>
                            </div>
                            <div class="activity-content">
                                <div class="activity-title">File uploaded to "test"</div>
                                <div class="activity-time">15 minutes ago</div>
                            </div>
                            <div class="activity-arrow">→</div>
                        </div>
                    </div>
                </div>
            </div>

            <!-- Servers Section -->
            <div id="section-servers" class="section" style="display:none;">
                <div class="page-header">
                    <h1>Servers</h1>
                    <p class="welcome-msg">Manage all your Minecraft servers</p>
                </div>
                <div style="display:flex;gap:0.5rem;align-items:center;margin-bottom:1rem;flex-wrap:wrap;">
                    <button class="btn btn-primary" onclick="openCreateModal()">+ Create Server</button>
                    <button class="btn btn-secondary" onclick="openImportModal()">Import Modpack</button>
                    <button class="btn btn-danger" id="deleteSelectedBtn" onclick="batchDeleteServers()" style="display:none;">Delete Selected</button>
                    <button class="btn btn-secondary" id="exportSelectedBtn" onclick="exportServers()" style="display:none;">Export</button>
                    <label style="display:flex;align-items:center;gap:0.35rem;color:var(--text-muted);font-size:0.85rem;margin-left:auto;cursor:pointer;user-select:none;">
                        <input type="checkbox" id="selectAllServers" onclick="toggleSelectAllServers(this)"> Select all
                    </label>
                    <span id="selectedCount" style="color:var(--text-muted);font-size:0.85rem;"></span>
                </div>
                <div id="serversGrid" class="servers-grid"></div>
            </div>

            <!-- Settings Section -->
            <div id="section-settings" class="section" style="display:none;">
                <div class="page-header">
                    <h1>Settings</h1>
                </div>
                <div class="settings-layout">
                    <div class="settings-side">
                    <button class="settings-nav-item" data-pane="servers" onclick="switchSettingsTab('servers')">Servers</button>
                    <button class="settings-nav-item active" data-pane="profile" onclick="switchSettingsTab('profile')">Profile</button>
                    <button class="settings-nav-item" data-pane="users" id="settingsTabUsers" onclick="switchSettingsTab('users')">Users</button>
                    </div>
                    <div class="settings-body">

                <!-- Servers (admin only) -->
                <div id="pane-servers" class="settings-pane" style="display:none;">
                    <div hidden></div>
                </div>

                <div id="pane-profile" class="settings-pane">
                    <div hidden></div>
                </div>

                <!-- Users (admin only) -->
                <div id="pane-users" class="settings-pane" style="display:none;">
                    <div hidden></div>
                </div>
                    </div>
                </div>
            </div>

        </main>

    <script>__COMMON_JS__</script>

    <script>
        const token = localStorage.getItem('token');
        if (!token) window.location.href = '/';

                function showSection(section) {
            document.querySelectorAll('.section').forEach(s => s.style.display = 'none');
            const el = document.getElementById('section-' + section);
            if (el) el.style.display = 'block';
            document.querySelectorAll('.nav-item').forEach(n => n.classList.remove('active'));
            const nav = document.getElementById('nav-' + section);
            if (nav) nav.classList.add('active');
            if (section === 'settings') { loadSettings(); }
            if (section === 'servers') { loadServers(); }
            if (window.location.hash !== '#' + section) {
                history.replaceState(null, '', '#' + section);
            }
        }

                        function switchSettingsTab(name) {
            document.querySelectorAll('.settings-nav-item').forEach(t => t.classList.remove('active'));
            const tab = document.querySelector('.settings-nav-item[data-pane="' + name + '"]');
            if (tab) tab.classList.add('active');
            document.querySelectorAll('.settings-pane').forEach(p => { p.style.display = 'none'; });
            const pane = document.getElementById('pane-' + name);
            if (pane) pane.style.display = 'block';
        }

        function currentUserRole() {
            return localStorage.getItem('permission') || 'viewer';
        }

        async function loadSettings() {
            const role = currentUserRole();
            const usersTab = document.getElementById('settingsTabUsers');
            const serversTab = document.querySelector('.settings-nav-item[data-pane="servers"]');
            if (usersTab) usersTab.style.display = role === 'admin' ? 'inline-block' : 'none';
            if (serversTab) serversTab.style.display = role === 'admin' ? 'inline-block' : 'none';
            if (role !== 'admin') switchSettingsTab('profile');
            await Promise.all([loadProfile(), loadApiKey(), loadSettingsUsers(), loadManagerStatus()]);
        }

 // replaced by a page script

 // replaced by a page script
 // replaced by a page script
 // replaced by a page script




        // ---- user management (admin) ----

 // replaced by a page script






        // ---- server settings (admin) ----
        // ---- manager self-update ----
 // replaced by a page script
 // replaced by a page script
 // replaced by a page script

        // Slider stops are minutes; index 0 means "off". auto_check and the
        // interval are two views of the same setting, so the slider drives both.
        const MGR_CHECK_STOPS = [0, 60, 360, 1440, 10080];
        const MGR_CHECK_NAMES = ['Off', 'Every hour', 'Every 6 hours', 'Every 24 hours', 'Every 7 days'];







        async function loadServers() {
            try {
                const res = await apiFetch('/servers');
                if (!res.ok) return;
                const servers = await res.json();
                const total = servers.length;
                const running = servers.filter(s => s.status === 'Running').length;
                const stopped = total - running;
                document.getElementById('totalServers').textContent = total;
                document.getElementById('runningServers').textContent = running;
                document.getElementById('stoppedServers').textContent = stopped;

                window._serversList = servers;
                renderMobileServers();
                const sidebarServers = document.getElementById('sidebarServers');
                if (sidebarServers) {
                    sidebarServers.innerHTML = '';
                    servers.forEach(s => {
                        const div = document.createElement('div');
                        const statusLower = s.status.toLowerCase();
                        const isOnline = s.status === 'Running';
                        div.className = 'server-item';
                        div.onclick = () => window.location.href = '/server/' + s.id;
                        div.innerHTML = '<div class="server-dot ' + statusLower + '"></div><div class="server-info"><div class="server-name">' + escapeHtml(s.name) + '</div><div class="server-status ' + statusLower + '">' + escapeHtml(s.status) + '</div></div>';
                        sidebarServers.appendChild(div);
                    });
                }

                // Render rich server cards
                const grid = document.getElementById('serversGrid');
                if (grid) {
                    grid.innerHTML = '';
                    if (servers.length === 0) {
                        grid.innerHTML = '<div class="servers-empty">No servers yet.<br>Create one to get started.</div>';
                    } else {
                        servers.forEach(s => grid.appendChild(buildServerCard(s)));
                    }
                }

                updateSelectionUI();

                // Live stats for running servers
                servers.filter(s => s.status === 'Running').forEach(s => fetchCardStats(s.id));

                if (servers.length > 0) {
                    try {
                        const statsRes = { ok: false };
                        if (statsRes.ok) {
                            const stats = await statsRes.json();
                            document.querySelector('.health-bar.cpu').style.width = stats.cpu_percent + '%';
                            document.querySelector('.health-value.cpu').textContent = stats.cpu_percent.toFixed(0) + '%';
                            document.querySelector('.health-bar.memory').style.width = stats.ram_percent + '%';
                            document.querySelector('.health-value.memory').textContent = stats.ram_percent.toFixed(0) + '%';
                        }
                    } catch (e) { console.error('Stats error:', e); }
                }
            } catch (e) {
                console.error('Failed to load servers:', e);
            }
        }

        function getServerTypeLabel(s) {
            const type = (s.server_type || '').toLowerCase();
            if ((s.curseforge_id != null && s.curseforge_id !== 0) || type === 'curseforge') return 'CurseForge Modpack';
            if (type === 'forge') return 'Forge';
            if (type === 'fabric') return 'Fabric';
            if (type === 'paper') return 'Paper';
            return 'Vanilla';
        }

        function uptimeText(s) {
            if (!s.started_timestamp) return '\u2014';
            const elapsed = Math.max(0, Math.floor(Date.now() / 1000) - s.started_timestamp);
            const d = Math.floor(elapsed / 86400);
            const h = Math.floor((elapsed % 86400) / 3600);
            const m = Math.floor((elapsed % 3600) / 60);
            if (d > 0) return d + 'd ' + h + 'h ' + m + 'm';
            if (h > 0) return h + 'h ' + m + 'm';
            return m + 'm';
        }

        function buildServerCard(s) {
            const card = document.createElement('div');
            card.className = 'server-card-item';
            card.dataset.id = s.id;
            const isRunning = s.status === 'Running';
            const statusCls = s.status.toLowerCase();
            card.innerHTML =
                '<div class="sc-head">'
                + '<input type="checkbox" class="server-select-checkbox" data-id="' + escapeHtml(s.id) + '" onclick="event.stopPropagation();updateSelectionUI();" title="Select server">'
                + '<div class="sc-head-main">'
                + '<div class="sc-title"><span class="sc-name">' + escapeHtml(s.name) + '</span>'
                + '<span class="server-status ' + statusCls + '">' + (isRunning ? '\u25cf Online' : '\u25cf ' + escapeHtml(s.status)) + '</span></div>'
                + '<div class="sc-sub">' + getServerTypeLabel(s) + ' \u00b7 v' + escapeHtml(formatVersion(s.version)) + '</div>'
                + '</div></div>'
                + '<div class="sc-stats">'
                + '<div class="sc-stat"><span class="sc-label">Uptime</span><span class="sc-value" data-stat="uptime">' + uptimeText(s) + '</span></div>'
                + '<div class="sc-stat"><span class="sc-label">Players</span><span class="sc-value" data-stat="players">' + (isRunning ? '\u2026' : '\u2014') + '</span></div>'
                + '<div class="sc-stat"><span class="sc-label">CPU</span><span class="sc-value" data-stat="cpu">' + (isRunning ? '\u2026' : '0.0%') + '</span><div class="sc-bar"><div data-bar="cpu"></div></div></div>'
                + '<div class="sc-stat"><span class="sc-label">Memory</span><span class="sc-value" data-stat="mem">' + (isRunning ? '\u2026' : '\u2014') + '</span><div class="sc-bar"><div data-bar="mem"></div></div></div>'
                + '</div>'
                + '<div class="sc-actions">'
                + '<button class="btn btn-primary btn-sm open-btn" data-id="' + s.id + '">Open</button>'
                + (isRunning
                    ? '<button class="btn btn-sm sc-stop" data-id="' + s.id + '">Stop</button>'
                    + '<button class="btn btn-sm sc-restart" data-id="' + s.id + '">Restart</button>'
                    : '<button class="btn btn-sm sc-start" data-id="' + s.id + '">Start</button>')
                + (isAdmin() ? '<button class="btn btn-danger btn-sm sc-delete" data-id="' + s.id + '" style="margin-left:auto;">Delete</button>' : '')
                + '</div>';
            return card;
        }

        async function fetchCardStats(serverId) {
            try {
                const res = await apiFetch('/servers/' + serverId + '/stats');
                if (!res.ok) return;
                const st = await res.json();
                const card = document.querySelector('.server-card-item[data-id="' + serverId + '"]');
                if (!card) return;
                const cpu = card.querySelector('[data-stat="cpu"]');
                const mem = card.querySelector('[data-stat="mem"]');
                const pl = card.querySelector('[data-stat="players"]');
                if (cpu) cpu.textContent = (st.cpu_percent || 0).toFixed(1) + '%';
                if (mem) mem.textContent = (st.ram_used || 0).toFixed(1) + ' GB';
                if (pl) pl.textContent = (st.players || 0) + ' / ' + (st.max_players || 20);
                const cpuBar = card.querySelector('[data-bar="cpu"]');
                const memBar = card.querySelector('[data-bar="mem"]');
                if (cpuBar) cpuBar.style.width = Math.min(100, st.cpu_percent || 0) + '%';
                if (memBar) memBar.style.width = Math.min(100, st.ram_percent || 0) + '%';
            } catch (e) {}
        }

        function handleServerCardAction(e) {
            const btn = e.target.closest('button');
            if (!btn) return;
            const id = btn.dataset.id;
            if (!id) return;
            if (btn.classList.contains('open-btn')) {
                window.location.href = '/server/' + id;
            } else if (btn.classList.contains('sc-start')) {
                apiFetch('/servers/' + id + '/start', { method: 'POST' }).then(() => loadServers()).catch(() => alert('Failed to start server'));
            } else if (btn.classList.contains('sc-stop')) {
                apiFetch('/servers/' + id + '/stop', { method: 'POST' }).then(() => loadServers()).catch(() => alert('Failed to stop server'));
            } else if (btn.classList.contains('sc-restart')) {
                apiFetch('/servers/' + id + '/restart', { method: 'POST' }).then(() => loadServers()).catch(() => alert('Failed to restart server'));
            } else if (btn.classList.contains('sc-delete')) {
                if (confirm('Delete server "' + id + '"? This removes all its files and cannot be undone.')) {
                    apiFetch('/servers/' + id, { method: 'DELETE' }).then(() => loadServers()).catch(() => alert('Failed to delete server'));
                }
            }
        }

        function formatVersion(version) {
            if (!version) return 'N/A';
            if (version.startsWith('curseforge-')) {
                return version.replace(/^curseforge-/, '').replace(/\.zip$/i, '');
            }
            return version;
        }


        function toggleSelectAllServers(checkbox) {
            document.querySelectorAll('.server-select-checkbox').forEach(cb => { cb.checked = checkbox.checked; });
            updateSelectionUI();
        }

        function updateSelectionUI() {
            const checkboxes = document.querySelectorAll('.server-select-checkbox');
            const checked = document.querySelectorAll('.server-select-checkbox:checked');
            const deleteBtn = document.getElementById('deleteSelectedBtn');
            const exportBtn = document.getElementById('exportSelectedBtn');
            const countSpan = document.getElementById('selectedCount');
            if (deleteBtn) deleteBtn.style.display = checked.length > 0 ? 'inline-block' : 'none';
            if (exportBtn) exportBtn.style.display = checked.length > 0 ? 'inline-block' : 'none';
            if (countSpan) countSpan.textContent = checked.length > 0 ? checked.length + ' selected' : '';
            const selectAll = document.getElementById('selectAllServers');
            if (selectAll) {
                selectAll.checked = checkboxes.length > 0 && checked.length === checkboxes.length;
                selectAll.indeterminate = checked.length > 0 && checked.length < checkboxes.length;
            }
        }

        function getSelectedServerIds() {
            return Array.from(document.querySelectorAll('.server-select-checkbox:checked')).map(cb => cb.dataset.id);
        }

        async function batchDeleteServers() {
            const ids = getSelectedServerIds();
            if (ids.length === 0) { alert('Please select at least one server'); return; }
            if (!confirm('Delete ' + ids.length + ' server(s)? This will remove all server files and cannot be undone.')) return;
            try {
                const res = await apiFetch('/servers/batch-delete', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ ids: ids })
                });
                const data = await res.json();
                if (data.success) {
                    alert('Deleted ' + (data.deleted ? data.deleted.length : 0) + ' server(s)');
                    await loadServers();
                } else {
                    alert('Delete failed: ' + (data.error || 'Unknown error'));
                }
            } catch (e) {
                alert('Delete failed: ' + e.message);
            }
        }

        function fmtBytes(n) {
            n = n || 0;
            if (n < 1024) return n + ' B';
            if (n < 1048576) return (n / 1024).toFixed(1) + ' KB';
            if (n < 1073741824) return (n / 1048576).toFixed(1) + ' MB';
            return (n / 1073741824).toFixed(2) + ' GB';
        }
        function fmtDuration(totalSeconds) {
            totalSeconds = Math.max(0, Math.floor(totalSeconds || 0));
            const m = Math.floor(totalSeconds / 60);
            const s = totalSeconds % 60;
            if (m > 0) return m + 'm ' + s + 's';
            return s + 's';
        }

        async function exportServers() {
            const ids = getSelectedServerIds();
            try {
                const res = await apiFetch('/servers/export', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ ids: ids })
                });
                if (!res.ok) {
                    const err = await res.json().catch(() => ({ error: 'Export failed' }));
                    alert('Export failed: ' + (err.error || 'Unknown error'));
                    return;
                }
                const data = await res.json();
                if (!data.job_id) {
                    alert('Export failed: no job id returned');
                    return;
                }
                showExportProgress(data.job_id, data.count || 0);
            } catch (e) {
                alert('Export failed: ' + e.message);
            }
        }

        function showExportProgress(jobId, count) {
            let closed = false;
            let pollTimer = null;
            const startTime = Date.now();

            const modal = document.createElement('div');
            modal.id = 'exportProgressModal';
            modal.style.cssText = 'position:fixed;top:0;left:0;width:100%;height:100%;background:rgba(0,0,0,0.7);display:flex;align-items:center;justify-content:center;z-index:1001;';
            modal.innerHTML = `
                <div style="position:relative;background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:1.5rem;width:95%;max-width:480px;margin:0 auto;">
                    <button id="exportCloseBtn" title="Close (export keeps running)" style="position:absolute;top:0.5rem;right:0.6rem;background:transparent;border:none;color:var(--text-muted);font-size:1.5rem;line-height:1;cursor:pointer;padding:0.2rem 0.5rem;">&times;</button>
                    <h3 style="margin-bottom:1rem;padding-right:2rem;">Exporting ${count} server(s)</h3>
                    <div id="expStatus" style="color:var(--accent-green);margin-bottom:0.5rem;">Starting...</div>
                    <div style="background:var(--bg-dark);border-radius:4px;height:16px;overflow:hidden;margin-bottom:0.75rem;">
                        <div id="expBar" style="background:var(--accent-green);height:100%;width:0%;transition:width 0.4s;"></div>
                    </div>
                    <div id="expDetail" style="color:var(--text-muted);font-size:0.85rem;margin-bottom:0.25rem;">Preparing...</div>
                    <div id="expEta" style="color:var(--text-muted);font-size:0.85rem;">Elapsed 0s</div>
                </div>
            `;
            document.body.appendChild(modal);
            modal.querySelector('#exportCloseBtn').onclick = () => {
                closed = true;
                modal.remove();
            };

            const poll = async () => {
                try {
                    const r = await apiFetch('/servers/export/' + jobId);
                    if (!r.ok) { pollTimer = setTimeout(poll, 2000); return; }
                    const st = await r.json();
                    const elapsed = (Date.now() - startTime) / 1000;
                    const totalBytes = st.total_bytes || 0;
                    const doneBytes = st.processed_bytes || 0;
                    const totalFiles = st.total_files || 0;
                    const doneFiles = st.processed_files || 0;

                    if (st.status === 'done') {
                        if (pollTimer) clearTimeout(pollTimer);
                        if (!closed) {
                            const bar = document.getElementById('expBar');
                            const stat = document.getElementById('expStatus');
                            const det = document.getElementById('expDetail');
                            const eta = document.getElementById('expEta');
                            if (bar) bar.style.width = '100%';
                            if (stat) stat.textContent = 'Complete!';
                            if (det) det.textContent = 'Zipped ' + fmtBytes(doneBytes) + ' (' + doneFiles + ' files)';
                            if (eta) eta.textContent = 'Finished in ' + fmtDuration(elapsed);
                        }
                        window.location.href = st.download_url;
                        return;
                    }
                    if (st.status === 'error') {
                        if (pollTimer) clearTimeout(pollTimer);
                        if (!closed) {
                            const stat = document.getElementById('expStatus');
                            if (stat) { stat.style.color = 'var(--accent-red)'; stat.textContent = 'Export failed: ' + (st.error || 'Unknown error'); }
                        } else {
                            alert('Export failed: ' + (st.error || 'Unknown error'));
                        }
                        return;
                    }

                    const pct = totalBytes > 0 ? Math.min(100, (doneBytes / totalBytes) * 100) : (totalFiles > 0 ? (doneFiles / totalFiles) * 100 : 0);
                    const speed = elapsed > 0 ? doneBytes / elapsed : 0;
                    const remaining = speed > 0 ? Math.max(0, (totalBytes - doneBytes) / speed) : 0;
                    if (!closed) {
                        const bar = document.getElementById('expBar');
                        const stat = document.getElementById('expStatus');
                        const det = document.getElementById('expDetail');
                        const eta = document.getElementById('expEta');
                        if (bar) bar.style.width = pct.toFixed(1) + '%';
                        if (stat) stat.textContent = 'Zipping... ' + pct.toFixed(0) + '%';
                        if (det) det.textContent = fmtBytes(doneBytes) + ' / ' + fmtBytes(totalBytes) + '  •  ' + doneFiles + ' / ' + totalFiles + ' files  •  ' + fmtBytes(speed) + '/s';
                        if (eta) eta.textContent = 'Elapsed ' + fmtDuration(elapsed) + '  •  About ' + fmtDuration(remaining) + ' left';
                    }
                    pollTimer = setTimeout(poll, 1000);
                } catch (e) {
                    pollTimer = setTimeout(poll, 2000);
                }
            };
            pollTimer = setTimeout(poll, 500);
        }

        function openImportModal() {
            const H = 'font-size:0.78rem;color:var(--text-muted);margin-top:0.3rem;';
            const modal = document.createElement('div');
            modal.id = 'importModal';
            modal.style.cssText = 'position:fixed;top:0;left:0;width:100%;height:100%;background:rgba(0,0,0,0.7);display:flex;align-items:center;justify-content:center;z-index:1000;';
            modal.innerHTML = `
                <div style="background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:1.5rem;width:95%;max-width:500px;max-height:90vh;overflow-y:auto;margin:0 auto;">
                    <div id="importForm">
                        <h3 style="margin-bottom:1rem;">Import server</h3>
                        <div style="margin-bottom:1rem;">
                            <label class="ui-label">Server .zip</label>
                            <input type="file" id="importFile" accept=".zip" class="ui-input">
                            <div style="${H}" id="importFileHint">A server folder or server pack packed as a .zip. Any size, as long as it fits on the disk.</div>
                        </div>
                        <div style="margin-bottom:1rem;">
                            <label class="ui-label">Server name</label>
                            <input type="text" id="importName" placeholder="Leave empty to use the file name" class="ui-input">
                        </div>
                        <div style="display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:0 0.75rem;margin-bottom:1rem;">
                            <div>
                                <label class="ui-label">Memory</label>
                                <div style="display:flex;align-items:stretch;">
                                    <input type="text" id="importMemoryNum" value="2" inputmode="numeric" autocomplete="off" maxlength="3" class="ui-input" style="border-top-right-radius:0;border-bottom-right-radius:0;min-width:0;">
                                    <span style="display:flex;align-items:center;padding:0 0.75rem;background:var(--bg-dark);border:1px solid var(--border);border-left:none;border-radius:0 4px 4px 0;color:var(--text-muted);">G</span>
                                </div>
                                <div style="${H}" id="importMemHint"></div>
                                <div style="font-size:0.8rem;color:var(--accent-red);margin-top:0.3rem;" id="importMemErr"></div>
                            </div>
                        </div>
                        <div id="importProgress" style="display:none;margin-bottom:1rem;">
                            <div style="display:flex;justify-content:space-between;font-size:0.85rem;margin-bottom:0.4rem;">
                                <span id="importStep">Uploading…</span><span id="importPct" style="color:var(--text-muted);"></span>
                            </div>
                            <div style="height:6px;background:var(--bg-dark);border-radius:3px;overflow:hidden;position:relative;">
                                <div id="importBar" style="position:absolute;top:0;bottom:0;left:0;width:0;background:var(--accent-green);border-radius:3px;transition:width .2s;"></div>
                            </div>
                        </div>
                        <div id="importError" style="display:none;margin-bottom:1rem;padding:0.6rem 0.75rem;border:1px solid rgba(239,68,68,.4);background:rgba(239,68,68,.08);border-radius:6px;color:var(--accent-red);font-size:0.85rem;"></div>
                        <div style="display:flex;gap:0.5rem;justify-content:flex-end;">
                            <button class="btn btn-secondary" id="importCancelBtn" onclick="closeImportModal()">Cancel</button>
                            <button class="btn btn-primary" id="importSubmitBtn" onclick="submitImportServer()">Import</button>
                        </div>
                    </div>
                    <div id="importDone" style="display:none;text-align:center;padding:0.5rem 0;">
                        <div style="width:48px;height:48px;margin:0 auto 0.75rem;border-radius:50%;background:rgba(34,197,94,.15);display:flex;align-items:center;justify-content:center;">
                            <svg viewBox="0 0 24 24" width="26" height="26" fill="none" stroke="var(--accent-green)" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="20 6 9 17 4 12"/></svg>
                        </div>
                        <h3 style="margin-bottom:0.35rem;">Server imported</h3>
                        <p id="importDoneName" style="font-weight:600;margin-bottom:0.25rem;"></p>
                        <p id="importDoneInfo" style="color:var(--text-muted);font-size:0.85rem;margin-bottom:1.25rem;"></p>
                        <div style="display:flex;gap:0.5rem;justify-content:center;">
                            <button class="btn btn-secondary" onclick="closeImportModal()">Done</button>
                            <button class="btn btn-primary" id="importOpenBtn">Open server</button>
                        </div>
                    </div>
                </div>
            `;
            document.body.appendChild(modal);
            const num = document.getElementById('importMemoryNum');
            num.addEventListener('input', function () {
                const d = num.value.replace(/[^0-9]/g, '');
                if (d !== num.value) num.value = d;
                document.getElementById('importMemErr').textContent = '';
            });
            num.addEventListener('keydown', function (e) { if (e.key === 'Enter') { e.preventDefault(); submitImportServer(); } });
            document.getElementById('importFile').addEventListener('change', function () {
                const file = this.files && this.files[0];
                const hint = document.getElementById('importFileHint');
                const nameIn = document.getElementById('importName');
                if (file) {
                    hint.textContent = file.name + ' · ' + importSize(file.size);
                    nameIn.placeholder = file.name.replace(/\.zip$/i, '');
                }
                document.getElementById('importError').style.display = 'none';
            });
            modal.addEventListener('mousedown', function (e) { if (e.target === modal && !window._importXhr) closeImportModal(); });
            apiFetch('/system/stats').then(function (r) { return r.ok ? r.json() : null; }).then(function (s) {
                if (s && s.memory_total_gb) {
                    window._importMachineGb = Number(s.memory_total_gb);
                    document.getElementById('importMemHint').textContent = 'This machine has ' + window._importMachineGb.toFixed(1) + ' GB.';
                }
            }).catch(function () {});
        }
        function importSize(b) {
            if (b >= 1073741824) return (b / 1073741824).toFixed(1) + ' GB';
            if (b >= 1048576) return (b / 1048576).toFixed(0) + ' MB';
            return Math.max(1, Math.round(b / 1024)) + ' KB';
        }
        function closeImportModal() {
            if (window._importXhr) { window._importXhr.abort(); window._importXhr = null; }
            const m = document.getElementById('importModal');
            if (m) m.remove();
        }
        function importShowError(msg) {
            const box = document.getElementById('importError');
            if (box) { box.textContent = msg; box.style.display = 'block'; }
            const prog = document.getElementById('importProgress');
            if (prog) prog.style.display = 'none';
        }
        async function submitImportServer() {
            if (window._importXhr) return;
            const fileInput = document.getElementById('importFile');
            const file = fileInput && fileInput.files && fileInput.files[0];
            if (!file) { importShowError('Choose a .zip file first.'); return; }
            const gb = parseInt(document.getElementById('importMemoryNum').value, 10);
            const maxGb = window._importMachineGb ? Math.floor(window._importMachineGb) : 0;
            if (!gb || gb < 1 || (maxGb && gb > maxGb)) {
                document.getElementById('importMemErr').textContent = maxGb ? ('Enter 1 to ' + maxGb + '.') : 'Enter a whole number of GB.';
                return;
            }
            const fd = new FormData();
            fd.append('file', file);
            const name = document.getElementById('importName').value.trim();
            if (name) fd.append('name', name);
            fd.append('memory', gb + 'G');

            const btn = document.getElementById('importSubmitBtn');
            const step = document.getElementById('importStep');
            const pct = document.getElementById('importPct');
            const bar = document.getElementById('importBar');
            document.getElementById('importError').style.display = 'none';
            document.getElementById('importProgress').style.display = 'block';
            btn.disabled = true; btn.textContent = 'Importing…';
            ['importFile', 'importName', 'importMemoryNum'].forEach(function (id) { document.getElementById(id).disabled = true; });
            step.textContent = 'Uploading…'; pct.textContent = ''; bar.style.width = '0';

            const xhr = new XMLHttpRequest();
            window._importXhr = xhr;
            xhr.open('POST', '/servers/import');
            const tk = localStorage.getItem('token') || '';
            xhr.setRequestHeader('Authorization', 'Bearer ' + (tk === 'cookie' ? '' : tk));
            xhr.upload.onprogress = function (e) {
                if (!e.lengthComputable) return;
                const p = Math.min(100, Math.round(e.loaded / e.total * 100));
                bar.style.width = p + '%';
                step.textContent = 'Uploading ' + importSize(e.loaded) + ' of ' + importSize(e.total);
                pct.textContent = p + '%';
            };
            xhr.upload.onload = function () {
                bar.style.width = '100%';
                step.textContent = 'Unpacking and setting up…';
                pct.textContent = '';
            };
            const finish = function () {
                window._importXhr = null;
                btn.disabled = false; btn.textContent = 'Import';
                ['importFile', 'importName', 'importMemoryNum'].forEach(function (id) { const e = document.getElementById(id); if (e) e.disabled = false; });
            };
            xhr.onerror = function () { finish(); importShowError('Import failed: the connection was lost.'); };
            xhr.onabort = function () { finish(); };
            xhr.onload = async function () {
                finish();
                let data;
                try { data = JSON.parse(xhr.responseText); } catch (_) {
                    const why = {
                        413: 'the web server in front of the panel refused a file this big (its nginx settings need updating)',
                        502: 'the panel stopped or restarted during the import',
                        503: 'the panel is not running',
                        504: 'the import took too long'
                    }[xhr.status] || ('the server answered HTTP ' + xhr.status);
                    data = { error: why };
                }
                if (xhr.status === 401) { window.location.href = '/'; return; }
                if (!(xhr.status >= 200 && xhr.status < 300 && data.success)) {
                    importShowError('Import failed: ' + (data.error || 'unknown error'));
                    return;
                }
                const TYPES = { curseforge: 'CurseForge modpack', forge: 'Forge', neoforge: 'NeoForge', fabric: 'Fabric', quilt: 'Quilt', vanilla: 'Vanilla', paper: 'Paper' };
                const kind = TYPES[data.server_type] || data.server_type || 'Server';
                const ver = (data.version || '').replace(/^curseforge-/, '');
                document.getElementById('importForm').style.display = 'none';
                document.getElementById('importDone').style.display = 'block';
                document.getElementById('importDoneName').textContent = data.name || data.id;
                document.getElementById('importDoneInfo').textContent =
                    kind + (ver && ver !== kind ? ' ' + ver : '') + ' · ' + gb + ' GB memory · ' + importSize(file.size) + ' imported';
                const open = document.getElementById('importOpenBtn');
                open.onclick = function () { window.location.href = '/server/' + encodeURIComponent(data.id); };
                open.focus();
                try { await loadServers(); } catch (e) {}
            };
            xhr.send(fd);
        }

        function openCreateModal() {
            const modal = document.createElement('div');
            modal.id = 'createModal';
            modal.style.cssText = 'position:fixed;top:0;left:0;width:100%;height:100%;background:rgba(0,0,0,0.7);display:flex;align-items:center;justify-content:center;z-index:1000;';
            modal.innerHTML = `
                <div style="background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:1.5rem;width:95%;max-width:500px;max-height:90vh;overflow-y:auto;margin:0 auto;">
                    <h3 style="margin-bottom:1rem;">Create Server</h3>
                    <div style="margin-bottom:1rem;">
                        <label class="ui-label">Server Name</label>
                        <input class="ui-input" type="text" id="createName" placeholder="My Server">
                    </div>
                    <div style="margin-bottom:1rem;">
                        <label class="ui-label">Server Type</label>
                        <select class="ui-input" id="createType" onchange="toggleCreateFields()">
                            <option value="vanilla">Vanilla</option>
                            <option value="paper">Paper</option>
                            <option value="fabric">Fabric</option>
                            <option value="forge">Forge</option>
                            <option value="curseforge">CurseForge Modpack</option>
                            <option value="manual">Manual (upload .zip)</option>
                        </select>
                    </div>
                    <div id="createVersionField" style="margin-bottom:1rem;">
                        <label class="ui-label">Minecraft Version</label>
                        <select class="ui-input" id="createVersion">
<option value="26.3" selected>26.3</option><option value="26.2">26.2</option><option value="26.1">26.1</option><option value="1.21.11">1.21.11</option><option value="1.21.10">1.21.10</option><option value="1.21.9">1.21.9</option><option value="1.21.8">1.21.8</option><option value="1.21.7">1.21.7</option><option value="1.21.6">1.21.6</option><option value="1.21.5">1.21.5</option><option value="1.21.4">1.21.4</option><option value="1.21.3">1.21.3</option><option value="1.21.2">1.21.2</option><option value="1.21.1">1.21.1</option><option value="1.21">1.21</option><option value="1.20.6">1.20.6</option><option value="1.20.5">1.20.5</option><option value="1.20.4">1.20.4</option><option value="1.20.3">1.20.3</option><option value="1.20.2">1.20.2</option><option value="1.20.1">1.20.1</option>
                        </select>
                    </div>
                    <div id="createModpackField" style="margin-bottom:1rem;display:none;">
                        <label class="ui-label">CurseForge Modpack ID</label>
                        <input class="ui-input" type="number" id="createModpackId" placeholder="e.g. 123456">
                    </div>
                    <div id="createZipField" style="margin-bottom:1rem;display:none;">
                        <label class="ui-label">Upload Modpack .zip</label>
                        <input class="ui-input" type="file" id="createZipFile" accept=".zip">
                    </div>
                    <div style="margin-bottom:1rem;">
                        <label class="ui-label">Memory (GB)</label>
                        <input class="ui-input" type="text" id="createMemory" value="2G">
                    </div>
                    <div id="createAutoUpdateField" style="margin-bottom:1rem;display:none;">
                        <label class="switch-row">
                            <span>Auto-update this modpack</span>
                            <span class="switch">
                                <input type="checkbox" id="createAutoUpdate">
                                <span class="slider"></span>
                            </span>
                        </label>
                    </div>
                    <div style="display:flex;gap:0.5rem;justify-content:flex-end;">
                        <button class="btn btn-secondary" onclick="closeCreateModal()">Cancel</button>
                        <button class="btn btn-primary" onclick="submitCreateServer()">Create</button>
                    </div>
                </div>
            `;
            document.body.appendChild(modal);
            const au = document.getElementById('createAutoUpdate');
            if (au) au.checked = false;
            toggleCreateFields();
        }
        function closeCreateModal() {
            const m = document.getElementById('createModal');
            if (m) m.remove();
        }
        function toggleCreateFields() {
            const type = document.getElementById('createType').value;
            document.getElementById('createVersionField').style.display = (type === 'curseforge' || type === 'manual') ? 'none' : 'block';
            document.getElementById('createModpackField').style.display = (type === 'curseforge') ? 'block' : 'none';
            document.getElementById('createZipField').style.display = (type === 'manual') ? 'block' : 'none';
            document.getElementById('createAutoUpdateField').style.display = (type === 'curseforge') ? 'block' : 'none';
        }
        async function submitCreateServer() {
            const name = document.getElementById('createName').value.trim();
            if (!name) { alert('Server name required'); return; }
            // Disable button and show loading
            const createBtn = document.querySelector('#createModal .btn-primary');
            if (createBtn) { createBtn.disabled = true; createBtn.textContent = 'Creating... (may take 30s)'; createBtn.style.opacity = '0.6'; }
            const type = document.getElementById('createType').value;
            const memory = document.getElementById('createMemory').value.trim() || '2G';
            const version = document.getElementById('createVersion').value.trim() || '26.3';
            const body = {name, server_type: type, mc_version: version, memory, accept_eula: true, auto_update: document.getElementById('createAutoUpdate').checked};
            if (type === 'curseforge') {
                const mid = parseInt(document.getElementById('createModpackId').value);
                if (!mid) { alert('Modpack ID required'); return; }
                body.modpack_id = mid;
            }
            const serverId = name.replace(/ /g, '-').toLowerCase();
            let progressInterval = null;
            const fmtMB = (n) => {
                const mb = n / (1024 * 1024);
                return mb >= 1 ? mb.toFixed(1) + ' MB' : Math.max(0, Math.round(n / 1024)) + ' KB';
            };

            // Shown only after the server has been accepted: closes the create
            // form and streams the build progress for CurseForge modpacks.
            const showProgressModal = () => {
                closeCreateModal();
                const pModal = document.createElement('div');
                pModal.id = 'progressModal';
                pModal.style.cssText = 'position:fixed;top:0;left:0;width:100%;height:100%;background:rgba(0,0,0,0.7);display:flex;align-items:center;justify-content:center;z-index:1001;';
                pModal.innerHTML = '<div style="background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:1.5rem;width:95%;max-width:500px;max-height:90vh;overflow-y:auto;"><h3 style="margin-bottom:1rem;">Creating Server</h3><div id="progressText" style="color:var(--accent-green);margin-bottom:0.35rem;">Starting...</div><div style="color:var(--text-muted);font-size:0.8rem;margin-bottom:0.5rem;"><span id="progressFrac">0 / 0 MB</span> &middot; <span id="progressPct">0%</span></div><div style="background:var(--bg-dark);border-radius:4px;height:16px;overflow:hidden;margin-bottom:1rem;"><div id="progressBar" style="background:var(--accent-green);height:100%;width:0%;transition:width 0.4s;"></div></div><div id="progressTerminal" style="background:#000;color:#0f0;font-family:monospace;font-size:0.75rem;padding:0.5rem;border-radius:4px;max-height:200px;overflow-y:auto;"></div></div>';
                document.body.appendChild(pModal);
                // Safety: never leave the modal stuck on screen.
                setTimeout(() => {
                    const pm = document.getElementById('progressModal');
                    if (pm) pm.remove();
                    clearInterval(progressInterval);
                    loadServers();
                }, 120000);
                progressInterval = setInterval(async () => {
                    try {
                        const pres = await apiFetch('/servers/' + serverId + '/creation-progress');
                        if (!pres.ok) return;
                        const pinfo = await pres.json();
                        const txt = document.getElementById('progressText');
                        if (txt) txt.textContent = pinfo.progress;
                        const dl = pinfo.downloaded || 0;
                        const tot = pinfo.total || 0;
                        const pct = pinfo.pct != null
                            ? pinfo.pct
                            : (tot > 0 ? Math.round((dl * 100) / tot) : 0);
                        const frac = document.getElementById('progressFrac');
                        if (frac) {
                            frac.textContent = fmtMB(dl) + ' / ' + (tot > 0 ? fmtMB(tot) : 'unknown');
                        }
                        const pctEl = document.getElementById('progressPct');
                        if (pctEl) pctEl.textContent = pct + '%';
                        const bar = document.getElementById('progressBar');
                        if (bar) bar.style.width = Math.max(2, Math.min(100, pct)) + '%';
                        const term = document.getElementById('progressTerminal');
                        if (term && pinfo.detail && term.textContent !== pinfo.detail) {
                            term.textContent = pinfo.detail;
                            term.scrollTop = term.scrollHeight;
                        }
                        if (pinfo.done) {
                            clearInterval(progressInterval);
                            const t = document.getElementById('progressText');
                            if (t) t.textContent = 'Complete! Server created.';
                            const b = document.getElementById('progressBar');
                            if (b) b.style.width = '100%';
                            if (pctEl) pctEl.textContent = '100%';
                            const pm = document.getElementById('progressModal');
                            if (pm) setTimeout(() => pm.remove(), 2000);
                            loadServers();
                            setTimeout(() => loadServers(), 3000);
                        }
                    } catch (e) {}
                }, 700);
            };

            try {
                const res = await apiFetch('/servers', {method:'POST', headers:{'Content-Type':'application/json'}, body: JSON.stringify(body)});
                if (!res.ok) {
                    const d = await res.json().catch(() => ({}));
                    alert('Failed: ' + (d.error || 'Unknown error'));
                    // Keep the form open so the input can be corrected and retried.
                    if (createBtn) { createBtn.disabled = false; createBtn.textContent = 'Create'; createBtn.style.opacity = '1'; }
                    return;
                }
                // Accepted: the create form is done for every server type.
                closeCreateModal();
                showProgressModal();
            } catch (e) {
                console.error('Create request error (may have timed out):', e);
                if (createBtn) { createBtn.disabled = false; createBtn.textContent = 'Create'; createBtn.style.opacity = '1'; }
            }
            loadServers();
            setTimeout(() => loadServers(), 2000);
            setTimeout(() => loadServers(), 5000);
            setTimeout(() => loadServers(), 10000);
            setTimeout(() => loadServers(), 20000);
            setTimeout(() => loadServers(), 30000);
        }

        async function checkAllUpdates(event) {
            const btn = event.target;
            const list = document.getElementById('updateList');
            list.innerHTML = '<p style="color:var(--text-muted);">Checking...</p>';
            const res = await apiFetch('/servers');
            if (!res.ok) { list.innerHTML = '<p style="color:var(--accent-red);">Failed to load servers</p>'; return; }
            const servers = await res.json();
            const cfServers = servers.filter(s => s.curseforge_id);
            if (cfServers.length === 0) { list.innerHTML = '<p style="color:var(--text-muted);">No CurseForge servers found</p>'; return; }
            list.innerHTML = '';
            for (const s of cfServers) {
                const card = document.createElement('div');
                card.style.cssText = 'background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:1rem;';
                card.innerHTML = '<h3 style="margin-bottom:0.5rem;">' + escapeHtml(s.name) + '</h3><p style="color:var(--text-muted);font-size:0.85rem;">Modpack ID: ' + escapeHtml(s.curseforge_id) + ' | Installed file: ' + escapeHtml(s.installed_file_id || 'N/A') + '</p><p id="upd_' + escapeHtml(s.id) + '" style="color:var(--text-muted);">Checking...</p><button class="btn btn-primary" style="margin-top:0.5rem;" onclick="performUpdate(event, \'' + escapeJsAttr(s.id) + '\')">Update Now</button>';
                list.appendChild(card);
                // Check update
                const checkRes = await apiFetch('/servers/' + s.id + '/update/check');
                if (checkRes.ok) {
                    const info = await checkRes.json();
                    const el = document.getElementById('upd_' + s.id);
                    if (info.has_update) {
                        el.textContent = 'Update available: ' + info.latest_file_name;
                        el.style.color = 'var(--accent-green)';
                    } else {
                        el.textContent = 'Up to date';
                        el.style.color = 'var(--text-muted)';
                    }
                }
            }
        }
        async function performUpdate(event, serverId) {
            const btn = event.target;
            btn.disabled = true; btn.textContent = 'Updating...';
            const res = await apiFetch('/servers/' + serverId + '/update/perform', {method:'POST'});
            const data = await res.json();
            alert(data.message || data.error || 'Done');
            btn.disabled = false; btn.textContent = 'Update Now';
            checkAllUpdates(event);
        }

        async function loadSystemStats() {
            try {
                const res = await apiFetch('/system/stats');
                if (!res.ok) return;
                const d = await res.json();
                document.getElementById('cpuBar').style.width = d.cpu_percent + '%';
                document.getElementById('cpuValue').textContent = d.cpu_percent.toFixed(1) + '%';
                document.getElementById('cpuDetails').textContent = d.cpu_cores + ' cores, load ' + d.load_avg.toFixed(2);
                document.getElementById('memBar').style.width = d.memory_percent + '%';
                document.getElementById('memValue').textContent = d.memory_percent.toFixed(1) + '%';
                document.getElementById('memDetails').textContent = d.memory_used_gb.toFixed(2) + ' GB / ' + d.memory_total_gb.toFixed(2) + ' GB';
                document.getElementById('diskBar').style.width = d.disk_percent + '%';
                document.getElementById('diskValue').textContent = d.disk_percent.toFixed(1) + '%';
                document.getElementById('diskDetails').textContent = d.disk_used_gb.toFixed(1) + ' GB / ' + d.disk_total_gb.toFixed(1) + ' GB';
            } catch (e) { console.error('Failed to load system stats:', e); }
        }

        function isAdmin() {
            return (localStorage.getItem('permission') || 'viewer') === 'admin';
        }

        function init() {
            const user = localStorage.getItem('username') || 'Admin';
            document.querySelector('.user-name').textContent = user;
            if (!isAdmin()) {
                const b = document.getElementById('deleteSelectedBtn');
                if (b) b.style.display = 'none';
            }
            loadServers();
            const validSections = ['dashboard', 'servers', 'settings'];
            const hashSection = (window.location.hash || '').replace('#', '');
            showSection(validSections.includes(hashSection) ? hashSection : 'dashboard');
            // "Create New Server" on a server page redirects here with ?create=1,
            // because the create form only exists on this page.
            if (new URLSearchParams(window.location.search).get('create') === '1') {
                history.replaceState(null, '', window.location.pathname + window.location.hash);
                openCreateModal();
            }
            loadSystemStats();
            setInterval(loadSystemStats, 5000);
            window.addEventListener('hashchange', () => {
                const h = (window.location.hash || '').replace('#', '');
                if (validSections.includes(h)) showSection(h);
            });
            const gridEl = document.getElementById('serversGrid');
            if (gridEl) gridEl.addEventListener('click', handleServerCardAction);
            setInterval(() => {
                const sec = document.getElementById('section-servers');
                if (sec && sec.style.display !== 'none') {
                    document.querySelectorAll('.server-card-item').forEach(card => fetchCardStats(card.dataset.id));
                }
            }, 15000);
        }
        if (document.readyState === 'loading') {
            document.addEventListener('DOMContentLoaded', init);
        } else {
            init();
        }
    </script>

    <!-- Mobile dropdown menu -->
    <div class="mobile-menu-overlay" id="mobileMenuOverlay" onclick="closeMobileMenu()"></div>
    <div class="mobile-menu-dropdown" id="mobileMenuDropdown">
        <div class="mobile-menu-section">Navigation</div>
        <div class="mobile-menu-item" onclick="mobileNav('dashboard')">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><polyline points="9 22 9 12 15 12 15 22"/></svg>
            Dashboard
        </div>
        <div class="mobile-menu-item" onclick="mobileNav('servers')">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="2" width="20" height="20" rx="2"/><path d="M6 6h12M6 12h12M6 18h12"/></svg>
            Servers
        </div>
        <div class="mobile-menu-item" onclick="mobileNav('settings')">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>
            Settings
        </div>
        <div class="mobile-menu-divider"></div>
        <div class="mobile-menu-section">Servers</div>
        <div id="mobileMenuServers"></div>
    </div>

    <script>
                                function mobileNav(section) {
            showSection(section);
            closeMobileMenu();
        }
    </script>
</body>
</html>"##;
