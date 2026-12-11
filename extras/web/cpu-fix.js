/* mc-web-manager UI add-on: show server CPU as a share of the whole machine.
 * The panel reports one CPU core = 100% and caps there, so a busy server always
 * reads "100%" on a 4-core box. msm-updater measures the real value; this swaps
 * it into every /servers/<id>/stats answer the page asks for.
 */
(function () {
  'use strict';
  if (typeof window.apiFetch !== 'function') return;
  var cache = null, cacheAt = 0, inflight = null;
  // Panel 0.0.95+ answers this itself; older panels: the helper. The login is
  // the session cookie; a stored 'cookie' placeholder is never sent as a token.
  function panelOrHelper(panelPath, helperPath, opts) {
    var t = ''; try { t = localStorage.getItem('token') || ''; } catch (e) {}
    var h = t && t !== 'cookie' ? { Authorization: 'Bearer ' + t } : {};
    var o = Object.assign({ credentials: 'same-origin', cache: 'no-store' }, opts || {}, { headers: h });
    return fetch(panelPath, o).then(function (r) {
      if (r.status !== 404) return r;
      return fetch(helperPath, Object.assign({}, o, { headers: { Authorization: 'Bearer ' + (t === 'cookie' ? 'cookie' : t) } }));
    });
  }

  function getCpu() {
    if (cache && Date.now() - cacheAt < 2500) return Promise.resolve(cache);
    if (inflight) return inflight;
    var tok = '';
    try { tok = localStorage.getItem('token') || ''; } catch (e) {}
    inflight = panelOrHelper('/servers-cpu', '/__msm/api/cpu')
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (d) { if (d) { cache = d; cacheAt = Date.now(); } return d; })
      .catch(function () { return null; })
      .then(function (d) { inflight = null; return d; });
    return inflight;
  }

  // Uptime: keep our own copy of the start time and tick it every second, so the
  // card never sits at 0s even if the panel's own ticker didn't start.
  var startedTs = null, INFO = /^\/servers\/([^\/?]+)$/;
  setInterval(function () {
    var el = document.getElementById('uptimeDisplay');
    var ts = window._serverStartedTs || startedTs;
    if (!el || !ts || el.textContent === '\u2014') return;
    var e = Math.max(0, Math.floor(Date.now() / 1000) - ts);
    el.textContent = Math.floor(e / 86400) + 'd ' + Math.floor(e % 86400 / 3600) + 'h ' + Math.floor(e % 3600 / 60) + 'm ' + (e % 60) + 's';
  }, 1000);

  var STATS = /^\/servers\/([^\/?]+)\/stats(\?|$)/;
  var orig = window.apiFetch;
  // The server page polls the same data from several places (info card, metrics,
  // sidebar) a few ms apart. Identical GETs within 1.5 s share one request; any
  // change (POST/DELETE, e.g. Start/Stop) clears the shared answers.
  var SHARE = /^\/servers(\/[^\/?]+(\/stats)?)?$/;
  var shared = {};
  window.apiFetch = function (path, options) {
    var method = options && options.method ? String(options.method).toUpperCase() : 'GET';
    if (method !== 'GET') { shared = {}; return orig.apply(this, arguments); }
    if (typeof path !== 'string' || !SHARE.test(path)) return orig.apply(this, arguments);
    var c = shared[path];
    if (!c || Date.now() - c.t > 1500) {
      var m = STATS.exec(path), sid = m ? decodeURIComponent(m[1]) : null;
      c = shared[path] = { t: Date.now(), p: Promise.all([orig.apply(this, arguments), m ? getCpu() : null]).then(function (a) {
        var res = a[0], cpu = a[1];
        if (!res) throw new Error('no response');
        return res.text().then(function (txt) {
          // a stopped server still reports its old start time; drop it so uptime stops counting
          if (!m && res.ok && path !== '/servers') {
            try { var inf = JSON.parse(txt); if (inf && inf.status !== 'Running' && inf.started_timestamp) { inf.started_timestamp = null; txt = JSON.stringify(inf); } } catch (e) {}
          }
          if (m && res.ok && cpu && cpu.servers) {
            try { var st = JSON.parse(txt); st.cpu_percent = cpu.servers[sid] != null ? cpu.servers[sid] : 0; txt = JSON.stringify(st); } catch (e) {}
          }
          return { status: res.status, statusText: res.statusText, ct: res.headers.get('Content-Type') || 'application/json', txt: txt };
        });
      }) };
      c.p.catch(function () { if (shared[path] === c) delete shared[path]; });
      // remember the start time for the uptime ticker
      var sidNow = typeof serverId !== 'undefined' ? serverId : null, im = sidNow && INFO.exec(path);
      if (im && decodeURIComponent(im[1]) === String(sidNow)) {
        c.p.then(function (r) { if (r.status === 200) { var d = JSON.parse(r.txt); startedTs = d.status === 'Running' ? (d.started_timestamp || null) : null; } }).catch(function () {});
      }
    }
    return c.p.then(function (r) { return new Response(r.txt, { status: r.status, statusText: r.statusText, headers: { 'Content-Type': r.ct } }); });
  };
})();
