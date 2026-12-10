/* mc-web-manager UI add-on: lighter background polling + hides the Schedule tab.
 * - Console polling (every 1 s) only runs while the Terminal tab is open and the
 *   browser tab is visible; it catches up at once when you come back.
 * - Server info / metrics / dashboard stats / card stats pause while the browser
 *   tab is hidden, and refresh once when it becomes visible again.
 * Must load before the panel's DOMContentLoaded handler starts its timers.
 */
(function () {
  'use strict';
  // Older logins stored the real token in browser storage; swap it for the placeholder
  // (the HttpOnly mc_session cookie carries the session now).
  try { var t0 = localStorage.getItem('token'); if (t0 && t0 !== 'cookie') localStorage.setItem('token', 'cookie'); } catch (e) {}
  var css = document.createElement('style');
  css.textContent = 'button.tab[onclick*="\'schedule\'"],#section-schedule,.nav-item[onclick*="templates"],.mobile-menu-item[onclick*="templates"]{display:none!important}';
  document.head.appendChild(css);

  // Sidebar "Create server": outlined instead of a solid green block, so the page's own
  // main button (e.g. Start) stays the most prominent thing on screen.
  var cs = document.createElement('style');
  cs.textContent = '.add-server-btn{background:transparent!important;color:var(--accent-green,#22c55e)!important;border:1px solid rgba(34,197,94,.55)!important;box-shadow:none!important;font-weight:500!important;padding:.45rem .75rem!important;font-size:.85rem!important}' +
    '.add-server-btn:hover{background:rgba(34,197,94,.08)!important;border-color:var(--accent-green,#22c55e)!important;transform:none!important}' +
    '.add-server-btn svg{width:14px!important;height:14px!important}';
  document.head.appendChild(cs);
  document.addEventListener('DOMContentLoaded', function () {
    Array.prototype.forEach.call(document.querySelectorAll('.add-server-btn span'), function (s) { if (/Create New Server/.test(s.textContent)) s.textContent = 'Create server'; });
  });
  if (typeof window.loadSchedule === 'function') window.loadSchedule = function () {};


  // Avatars: a user without a picture gets a broken image. Show a green letter instead
  // (first letter of the username in the /avatars/<name> link, or of the signed-in user).
  function letterAvatar(img) {
    if (img.dataset.msmLetter) return;
    var src = img.getAttribute('src') || '';
    var m = src.match(/\/avatars\/([^?#\/]+)/);
    var who = m ? decodeURIComponent(m[1]) : '';
    if (!who) { try { who = localStorage.getItem('username') || ''; } catch (e) {} }
    var ch = (who.charAt(0) || '?').toUpperCase().replace(/[<>&"']/g, '?');
    img.dataset.msmLetter = '1';
    img.alt = who ? who + ' (no picture)' : 'No picture';
    img.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(
      '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect width="64" height="64" fill="#1f3a2a"/>' +
      '<text x="32" y="34" text-anchor="middle" dominant-baseline="middle" font-family="system-ui,Segoe UI,Arial,sans-serif" font-size="30" font-weight="600" fill="#4ade80">' + ch + '</text></svg>');
  }
  document.addEventListener('error', function (e) {
    var t = e.target;
    if (t && t.tagName === 'IMG' && /\/avatars\//.test(t.getAttribute('src') || '')) letterAvatar(t);
  }, true);
  // a new picture (upload / Use letter) gets a fresh link: allow the fallback again
  new MutationObserver(function (ms) {
    ms.forEach(function (m) { var t = m.target; if (t.tagName === 'IMG' && /\/avatars\//.test(t.getAttribute('src') || '')) delete t.dataset.msmLetter; });
  }).observe(document.documentElement, { subtree: true, attributes: true, attributeFilter: ['src'] });
  function sweep() {
    Array.prototype.forEach.call(document.querySelectorAll('img[src*="/avatars/"]'), function (img) {
      if (img.complete && img.naturalWidth === 0) letterAvatar(img);
    });
  }
  document.addEventListener('DOMContentLoaded', sweep);
  window.addEventListener('load', sweep);

  function wrap(name, extraCheck) {
    var orig = window[name];
    if (typeof orig !== 'function') return null;
    window[name] = function () {
      if (document.hidden) return Promise.resolve();
      if (extraCheck && !extraCheck()) return Promise.resolve();
      return orig.apply(this, arguments);
    };
    return orig;
  }

  var term = document.getElementById('section-terminal');
  var termOpen = function () { return !term || term.classList.contains('active'); };
  var pollOrig = wrap('pollConsole', termOpen);
  var infoOrig = wrap('loadServerInfo');
  var metOrig = wrap('loadMetrics');
  var sysOrig = wrap('loadSystemStats');
  wrap('fetchCardStats');

  // catch up when the tab becomes visible again / the Terminal tab is opened
  document.addEventListener('visibilitychange', function () {
    if (document.hidden) return;
    if (pollOrig && termOpen()) pollOrig();
    if (infoOrig) infoOrig();
    if (metOrig) metOrig();
    if (sysOrig) sysOrig();
  });
  if (term && pollOrig) {
    new MutationObserver(function () { if (termOpen() && !document.hidden) pollOrig(); })
      .observe(term, { attributes: true, attributeFilter: ['class'] });
  }
})();
