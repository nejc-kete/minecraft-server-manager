/* mc-web-manager UI add-on: better Logs tab.
 * Coloured lines with numbers, search with highlight and next/prev, level filters
 * (All / Warnings / Errors), download, wrap toggle, jump to top/end, and the log
 * limits as one line that saves by itself. Log text is only ever put in as text.
 */
(function () {
  'use strict';
  var sec = document.getElementById('section-logs');
  if (!sec || typeof window.apiFetch !== 'function') return;
  var oldWrap = sec.firstElementChild;
  if (!oldWrap) return;

  var css = document.createElement('style');
  css.textContent = [
    '#msmLogs{padding:1rem;font-size:.9rem}',
    '#msmLogs .row{display:flex;align-items:center;gap:.5rem;flex-wrap:wrap}',
    '#msmLogs .in{display:flex;align-items:center;gap:.4rem;background:var(--bg-dark);border:1px solid var(--border);border-radius:6px;padding:0 .6rem;min-height:36px;box-sizing:border-box}',
    '#msmLogs .in:focus-within{border-color:var(--accent-green)}',
    '#msmLogs .in input,#msmLogs .in select{background:transparent;border:0;outline:0;color:var(--text);font:inherit;padding:.45rem 0;min-width:0}',
    '#msmLogs .in select{cursor:pointer}#msmLogs .in select option{background:#222}',
    '#msmLogs .mut{color:var(--text-muted);font-size:.8rem;white-space:nowrap}',
    '#msmLogs .ib{display:inline-flex;align-items:center;justify-content:center;gap:.3rem;min-width:36px;height:36px;padding:0 .55rem;background:transparent;border:1px solid var(--border);border-radius:6px;color:var(--text-muted);cursor:pointer;font:inherit;font-size:.8rem}',
    '#msmLogs .ib:hover{color:var(--text);border-color:#4a4a4a}#msmLogs .ib.on{color:var(--accent-green);border-color:var(--accent-green)}',
    '#msmLogs .sb{background:none;border:0;color:var(--text-muted);cursor:pointer;padding:.15rem;display:inline-flex}#msmLogs .sb:hover{color:var(--text)}',
    '#msmLogs .chip{background:transparent;border:1px solid var(--border);border-radius:999px;padding:.25rem .7rem;font:inherit;font-size:.78rem;color:var(--text-muted);cursor:pointer}',
    '#msmLogs .chip:hover{color:var(--text)}#msmLogs .chip.on{border-color:var(--accent-green);color:var(--accent-green)}',
    '#msmLogs .chip.w.on{border-color:#fbbf24;color:#fbbf24}#msmLogs .chip.e.on{border-color:#f87171;color:#f87171}',
    '#msmLogs .lk{background:none;border:0;color:var(--text);cursor:pointer;font:inherit;font-size:.8rem;padding:0}#msmLogs .lk:hover{color:var(--accent-green)}',
    '#mlView{background:#0e0e0e;border:1px solid var(--border);border-radius:8px;margin-top:.75rem;height:62vh;min-height:240px;overflow:auto;box-sizing:border-box;font-family:ui-monospace,Menlo,Consolas,monospace;font-size:12.5px;line-height:1.55;padding:.4rem 0 1.2rem}',
    '#mlView .ll{display:flex;gap:.8rem;padding:0 .75rem;white-space:pre}',
    '#mlView.wrap .ll{white-space:pre-wrap;word-break:break-word}',
    '#mlView .n{color:#4a4a4a;min-width:3.2em;text-align:right;flex-shrink:0;user-select:none}',
    '#mlView .t{min-width:0}',
    '#mlView .ts{color:#6b6b6b}#mlView .thr{color:#7c8a9e}#mlView .w{color:#fbbf24}#mlView .e{color:#f87171}#mlView .st{color:#b45454}',
    '#mlView .j{color:#4ade80}#mlView .lv{color:#fb923c}#mlView .c{color:#67e8f9}#mlView .ok{color:#22c55e;font-weight:600}',
    '#mlView mark{background:rgba(251,191,36,.25);color:#fde68a;border-radius:2px;padding:0}',
    '#mlView mark.cur{background:#fbbf24;color:#1c1c1c}',
    '#mlView .note{color:var(--text-muted);padding:.4rem .75rem;font-family:inherit}',
    '#msmLogs .ft{display:flex;justify-content:space-between;align-items:center;gap:.75rem;flex-wrap:wrap;margin-top:.75rem;font-size:.82rem;color:var(--text-muted)}',
    '#msmLogs .ft input{width:56px;background:var(--bg-dark);border:1px solid var(--border);border-radius:6px;color:var(--text);font:inherit;padding:.25rem .4rem;text-align:center}',
    '#msmLogs .ft input.bad{border-color:var(--accent-red)}#msmLogs .ft input:focus{outline:0;border-color:var(--accent-green)}',
    '#mlSaved.ok{color:var(--accent-green)}#mlSaved.bad{color:var(--accent-red)}'
  ].join('\n');
  document.head.appendChild(css);

  var SVG = {
    search: '<path d="M10 4a6 6 0 1 0 0 12a6 6 0 0 0 0-12zM21 21l-6.5-6.5"/>',
    up: '<path d="M6 15l6-6l6 6"/>', down: '<path d="M6 9l6 6l6-6"/>',
    refresh: '<path d="M20 11a8 8 0 1 0-2.3 5.7M20 4v7h-7"/>',
    download: '<path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2M7 11l5 5l5-5M12 4v12"/>',
    wrap: '<path d="M4 6h16M4 12h13a3 3 0 0 1 0 6h-4l2-2m0 4l-2-2M4 18h5"/>'
  };
  function ic(n) { return '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' + SVG[n] + '</svg>'; }

  var ui = document.createElement('div');
  ui.id = 'msmLogs';
  ui.innerHTML =
    '<div class="row">' +
      '<div class="in" style="min-width:230px;flex:0 1 320px"><select id="mlFile" aria-label="Log file" style="flex:1"></select></div>' +
      '<div class="in" style="flex:1 1 260px">' + ic('search').replace('<svg', '<svg style="color:var(--text-muted);flex-shrink:0"') +
        '<input id="mlQ" type="search" placeholder="Search this log" style="flex:1" autocomplete="off">' +
        '<span class="mut" id="mlCnt"></span>' +
        '<button class="sb" id="mlPrev" type="button" aria-label="Previous match" title="Previous (Shift+Enter)">' + ic('up') + '</button>' +
        '<button class="sb" id="mlNext" type="button" aria-label="Next match" title="Next (Enter)">' + ic('down') + '</button>' +
      '</div>' +
      '<button class="ib" id="mlRefresh" type="button" aria-label="Refresh" title="Refresh">' + ic('refresh') + '</button>' +
      '<button class="ib" id="mlDl" type="button" aria-label="Download" title="Download this log">' + ic('download') + '</button>' +
      '<button class="ib" id="mlWrap" type="button" aria-label="Wrap long lines" title="Wrap long lines">' + ic('wrap') + '</button>' +
    '</div>' +
    '<div class="row" style="margin-top:.75rem">' +
      '<button class="chip on" data-f="all" type="button">All <span id="mlNA"></span></button>' +
      '<button class="chip w" data-f="warn" type="button">Warnings <span id="mlNW"></span></button>' +
      '<button class="chip e" data-f="err" type="button">Errors <span id="mlNE"></span></button>' +
      '<span class="mut" style="margin-left:auto">Jump to <button class="lk" id="mlTop" type="button">top</button> · <button class="lk" id="mlEnd" type="button">end</button></span>' +
    '</div>' +
    '<div id="mlView" tabindex="0" aria-label="Log lines"><div class="note">Loading logs…</div></div>' +
    '<div class="ft">' +
      '<span>Keep the last <input id="mlMax" type="number" min="1" max="100" aria-label="Logs to keep"> logs · delete logs older than <input id="mlDays" type="number" min="0" max="365" aria-label="Days to keep logs"> days <span style="opacity:.7">(0 = never)</span></span>' +
      '<span id="mlSaved">Saves by itself · cleaned hourly</span>' +
    '</div>';
  oldWrap.style.display = 'none';
  sec.insertBefore(ui, oldWrap);

  var $ = function (id) { return document.getElementById(id); };
  var view = $('mlView');
  try { if (localStorage.getItem('msm_logs_wrap') === '1') { view.classList.add('wrap'); $('mlWrap').classList.add('on'); } } catch (e) {}

  // ---- parsing / colouring
  var ANSI = /\x1b\[[0-9;]*[A-Za-z]/g;
  var HEAD = /^(\[(?:\d{1,2}[A-Za-z]{3}\d{4} )?\d{1,2}:\d{2}:\d{2}(?:\.\d+)?\])(\s*)(\[[^\]]*?\/(INFO|WARN|WARNING|ERROR|FATAL|DEBUG|TRACE)\](?:\s*\[[^\]]*\])?:?)?(.*)$/;
  function cls(level, msg, whole) {
    if (/^\s+at\s|^\s+\.\.\.\s\d+\s(more|common frames omitted)|^\s+~\[/.test(whole)) return 'st';
    if (/^(Caused by:|Suppressed:)|^[\w.$]+(Exception|Error|Throwable)(:|$)/.test(whole.trim())) return 'e';
    if (level === 'ERROR' || level === 'FATAL') return 'e';
    if (level === 'WARN' || level === 'WARNING') return 'w';
    if (/Done \([\d.]+s\)!/.test(msg)) return 'ok';
    if (/\bjoined the game\b/.test(msg)) return 'j';
    if (/\bleft the game\b|\blost connection\b/.test(msg)) return 'lv';
    if (/^\s*(\[Not Secure\]\s*)?<[^>]{1,40}>\s/.test(msg)) return 'c';
    return '';
  }
  // each line: {n, text, parts:[[cls,text],...], lvl:'w'|'e'|''}; continuation lines inherit the entry level
  function parse(lines) {
    var out = [], entry = '', inTrace = false;
    for (var i = 0; i < lines.length; i++) {
      var line = String(lines[i]).replace(ANSI, '');
      var m = HEAD.exec(line), parts, lvl, start = false;
      if (m) {
        var level = m[4] ? m[4].toUpperCase() : '';
        var c = cls(level, m[5], m[5]);
        parts = [['ts', m[1]], ['', m[2]]];
        if (m[3]) parts.push(['thr', m[3]]);
        parts.push([c, m[5]]);
        entry = c === 'e' ? 'e' : c === 'w' ? 'w' : '';
        inTrace = c === 'e';
        lvl = entry; start = true;
      } else {
        var c2 = cls('', line, line);
        if (!c2 && inTrace && /^\s/.test(line)) c2 = 'st';
        if (c2 === 'e' || c2 === 'st') { inTrace = true; if (!entry) { entry = 'e'; start = true; } }
        else if (line.trim() && !/^\s/.test(line)) { inTrace = false; }
        parts = [[c2, line]];
        lvl = c2 === 'e' || c2 === 'st' ? 'e' : entry;
      }
      out.push({ n: i + 1, text: line, parts: parts, lvl: lvl, start: start });
    }
    return out;
  }

  var MAX_SHOW = 20000;
  var state = { files: [], file: '', raw: [], lines: [], filter: 'all', q: '', marks: [], cur: -1 };

  function fmtSize(b) { return b >= 1048576 ? (b / 1048576).toFixed(1) + ' MB' : b >= 1024 ? Math.round(b / 1024) + ' KB' : b + ' B'; }
  function ago(iso) {
    var t = Date.parse(iso); if (!t) return '';
    var s = (Date.now() - t) / 1000;
    if (s < 90) return 'now';
    if (s < 3600) return Math.round(s / 60) + ' min ago';
    if (s < 86400) return Math.round(s / 3600) + ' h ago';
    return Math.round(s / 86400) + ' d ago';
  }
  function num(n) { return n.toLocaleString(); }

  function render(keepScroll) {
    var q = state.q.toLowerCase();
    var f = state.filter;
    var shown = state.lines.filter(function (l) { return f === 'all' || (f === 'warn' ? l.lvl === 'w' : l.lvl === 'e'); });
    var cut = shown.length > MAX_SHOW ? shown.length - MAX_SHOW : 0;
    var frag = document.createDocumentFragment();
    if (cut) { var nt = document.createElement('div'); nt.className = 'note'; nt.textContent = 'Showing the last ' + num(MAX_SHOW) + ' of ' + num(shown.length) + ' lines. Download the log to see all of it.'; frag.appendChild(nt); }
    var marks = [];
    for (var i = cut; i < shown.length; i++) {
      var l = shown[i];
      var row = document.createElement('div'); row.className = 'll';
      var n = document.createElement('span'); n.className = 'n'; n.textContent = l.n;
      var t = document.createElement('span'); t.className = 't';
      for (var p = 0; p < l.parts.length; p++) {
        var cl = l.parts[p][0], tx = l.parts[p][1];
        if (!tx) continue;
        var holder = cl ? document.createElement('span') : t;
        if (cl) { holder.className = cl; t.appendChild(holder); }
        if (q && tx.toLowerCase().indexOf(q) > -1) {
          var low = tx.toLowerCase(), pos = 0, k;
          while ((k = low.indexOf(q, pos)) > -1) {
            if (k > pos) holder.appendChild(document.createTextNode(tx.slice(pos, k)));
            var mk = document.createElement('mark'); mk.textContent = tx.slice(k, k + q.length);
            holder.appendChild(mk); marks.push(mk);
            pos = k + q.length;
          }
          if (pos < tx.length) holder.appendChild(document.createTextNode(tx.slice(pos)));
        } else {
          holder.appendChild(document.createTextNode(tx));
        }
      }
      row.appendChild(n); row.appendChild(t); frag.appendChild(row);
    }
    if (!shown.length) {
      var em = document.createElement('div'); em.className = 'note';
      em.textContent = !state.lines.length ? 'This log is empty.' : f === 'err' ? 'No errors in this log.' : 'No warnings in this log.';
      frag.appendChild(em);
    }
    var top = view.scrollTop;
    view.textContent = '';
    view.appendChild(frag);
    state.marks = marks;
    state.cur = -1;
    if (q && marks.length) go(0, true);
    else if (keepScroll) view.scrollTop = top;
    else view.scrollTop = view.scrollHeight;
    $('mlCnt').textContent = q ? (marks.length ? '' : 'No matches') : '';
    if (q && marks.length) updCount();
  }
  function updCount() { $('mlCnt').textContent = (state.cur + 1) + ' of ' + num(state.marks.length); }
  function go(i, initial) {
    var m = state.marks; if (!m.length) return;
    if (state.cur > -1 && m[state.cur]) m[state.cur].classList.remove('cur');
    if (initial) {
      // start at the first match after the bottom-most third, i.e. nearest the newest lines
      i = m.length - 1;
    }
    state.cur = (i + m.length) % m.length;
    var el = m[state.cur]; el.classList.add('cur');
    var r = el.getBoundingClientRect(), v = view.getBoundingClientRect();
    view.scrollTop += (r.top - v.top) - view.clientHeight / 2;
    updCount();
  }
  function counts() {
    var w = 0, e = 0;
    for (var i = 0; i < state.lines.length; i++) { var L = state.lines[i]; if (!L.start) continue; if (L.lvl === 'w') w++; else if (L.lvl === 'e') e++; }
    $('mlNA').textContent = num(state.lines.length); $('mlNW').textContent = num(w); $('mlNE').textContent = num(e);
  }

  async function loadFile(name, keepScroll) {
    if (!name) return;
    state.file = name;
    try {
      var r = await apiFetch('/servers/' + serverId + '/logs?file=' + encodeURIComponent(name));
      if (!r.ok) { view.innerHTML = '<div class="note"></div>'; view.firstChild.textContent = "Couldn't open " + name + ' (HTTP ' + r.status + ').'; return; }
      var d = await r.json();
      state.raw = d.logs || [];
      state.lines = parse(state.raw);
      counts();
      render(keepScroll);
    } catch (e) { console.error('Failed to load log:', e); }
  }

  async function loadList(keepScroll) {
    try {
      var r = await apiFetch('/servers/' + serverId + '/logs/list');
      if (!r.ok) return;
      var d = await r.json();
      var files = (d.logs || []).slice().sort(function (a, b) {
        if (a.name === 'latest.log') return -1; if (b.name === 'latest.log') return 1;
        return String(b.modified_at).localeCompare(String(a.modified_at));
      });
      state.files = files;
      var s = $('mlFile'), cur = state.file;
      s.textContent = '';
      files.forEach(function (f) {
        var o = document.createElement('option'); o.value = f.name;
        o.textContent = f.name + '  ·  ' + fmtSize(f.size || 0) + (f.modified_at ? '  ·  ' + ago(f.modified_at) : '');
        s.appendChild(o);
      });
      if (!files.length) { view.innerHTML = '<div class="note">No log files yet. They appear after the server has started once.</div>'; return; }
      if (!cur || !files.some(function (f) { return f.name === cur; })) cur = files[0].name;
      s.value = cur;
      await loadFile(cur, keepScroll);
    } catch (e) { console.error('Failed to load logs:', e); }
  }

  // ---- log limits (auto-save)
  var saveT = null, cfgLoaded = false;
  async function loadCfg() {
    try {
      var r = await apiFetch('/servers/' + serverId + '/logs/config');
      if (!r.ok) return;
      var d = await r.json();
      $('mlMax').value = d.max_logs || 10;
      $('mlDays').value = d.remove_old_logs || 0;
      cfgLoaded = true;
    } catch (e) {}
  }
  function scheduleSave() {
    var mx = $('mlMax'), dy = $('mlDays'), st = $('mlSaved');
    var a = parseInt(mx.value, 10), b = parseInt(dy.value, 10);
    var badA = !(a >= 1 && a <= 100), badB = !(b >= 0 && b <= 365);
    mx.classList.toggle('bad', badA); dy.classList.toggle('bad', badB);
    clearTimeout(saveT);
    if (badA || badB) { st.className = 'bad'; st.textContent = badA ? 'Keep 1 to 100 logs' : 'Use 0 to 365 days'; return; }
    st.className = ''; st.textContent = 'Saving…';
    saveT = setTimeout(async function () {
      try {
        var r = await apiFetch('/servers/' + serverId + '/logs/config', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ max_logs: a, remove_old_logs: b }) });
        if (r.ok) { st.className = 'ok'; st.textContent = 'Saved · cleaned hourly'; loadList(true); }
        else { st.className = 'bad'; st.textContent = "Couldn't save (HTTP " + r.status + ')'; }
      } catch (e) { st.className = 'bad'; st.textContent = "Couldn't save"; }
    }, 700);
  }

  // ---- events
  $('mlFile').addEventListener('change', function () { loadFile(this.value); });
  $('mlRefresh').addEventListener('click', function () { loadList(true); });
  var qT = null;
  $('mlQ').addEventListener('input', function () { clearTimeout(qT); var v = this.value; qT = setTimeout(function () { state.q = v; render(true); }, 200); });
  $('mlQ').addEventListener('keydown', function (e) {
    if (e.key === 'Enter') { e.preventDefault(); if (state.q !== this.value) { state.q = this.value; render(true); } else go(state.cur + (e.shiftKey ? -1 : 1)); }
    else if (e.key === 'Escape') { this.value = ''; state.q = ''; render(true); }
  });
  $('mlNext').addEventListener('click', function () { go(state.cur + 1); });
  $('mlPrev').addEventListener('click', function () { go(state.cur - 1); });
  $('mlWrap').addEventListener('click', function () {
    var on = view.classList.toggle('wrap'); this.classList.toggle('on', on);
    try { localStorage.setItem('msm_logs_wrap', on ? '1' : '0'); } catch (e) {}
  });
  $('mlDl').addEventListener('click', function () {
    if (!state.file) return;
    var blob = new Blob([state.raw.join('\n') + '\n'], { type: 'text/plain' });
    var a = document.createElement('a'); a.href = URL.createObjectURL(blob);
    a.download = serverId + '-' + state.file.replace(/\.gz$/, '');
    document.body.appendChild(a); a.click(); a.remove();
    setTimeout(function () { URL.revokeObjectURL(a.href); }, 2000);
  });
  $('mlTop').addEventListener('click', function () { view.scrollTop = 0; });
  $('mlEnd').addEventListener('click', function () { view.scrollTop = view.scrollHeight; });
  Array.prototype.forEach.call(ui.querySelectorAll('.chip'), function (c) {
    c.addEventListener('click', function () {
      Array.prototype.forEach.call(ui.querySelectorAll('.chip'), function (x) { x.classList.toggle('on', x === c); });
      state.filter = c.getAttribute('data-f'); render(false);
    });
  });
  $('mlMax').addEventListener('input', scheduleSave);
  $('mlDays').addEventListener('input', scheduleSave);

  // the panel calls these by name; point them at the new view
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
  var firstLoad = true;
  window.loadLogs = whenOpen(function () { var keep = !firstLoad; firstLoad = false; return loadList(keep); });
  window.loadSelectedLog = function () { return loadFile(state.file || ($('mlFile').value), true); };
  window.loadLogsConfig = whenOpen(loadCfg);
  window.saveLogsConfig = scheduleSave;

  // size the log box so the whole tab (incl. the log limits line) fits in the window
  var ft = ui.querySelector('.ft');
  function fit() {
    if (!sec.offsetParent) return;
    var top = view.getBoundingClientRect().top + window.scrollY;
    var h = window.innerHeight - top - ft.offsetHeight - 28;
    view.style.height = Math.max(240, Math.floor(h)) + 'px';
  }
  window.addEventListener('resize', fit);
  new MutationObserver(fit).observe(sec, { attributes: true, attributeFilter: ['class', 'style'] });
  setTimeout(fit, 0);

  // the panel's start-up code calls this for us; load here only if that already happened
  if (document.readyState !== 'loading') { window.loadLogs(); loadCfg(); }
})();
