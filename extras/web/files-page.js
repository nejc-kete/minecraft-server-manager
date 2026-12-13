/* mc-web-manager UI add-on: compact Files tab.
 * Rows with size and modified date (from the panel), clickable path, filter,
 * sort, checkboxes with bulk download (zip) / delete, and a ⋯ menu per row
 * (edit, download, rename, extract, delete). Uploads, new folder and the editor
 * reuse the panel's own functions. Names are only ever inserted as text.
 */
(function () {
  'use strict';
  var sec = document.getElementById('section-files');
  if (!sec || typeof window.apiFetch !== 'function') return;
  var oldWrap = sec.firstElementChild;
  if (!oldWrap) return;
  var getCP = function () { try { return currentPath; } catch (e) { return ''; } };   // panel's `let currentPath`
  var setCP = function (p) { try { currentPath = p; } catch (e) {} };

  var css = document.createElement('style');
  css.textContent = [
    '#msmFl{padding:1rem;font-size:.9rem}',
    '#msmFl .row{display:flex;align-items:center;gap:.5rem;flex-wrap:wrap}',
    '#msmFl .bc{display:flex;align-items:center;gap:.3rem;flex-wrap:wrap;min-width:0;font-size:.92rem}',
    '#msmFl .bc button{background:none;border:0;color:var(--text-muted);cursor:pointer;font:inherit;padding:.15rem .25rem;border-radius:4px}',
    '#msmFl .bc button:hover{color:var(--text);background:rgba(255,255,255,.05)}#msmFl .bc button.cur{color:var(--text);cursor:default;background:none}',
    '#msmFl .bc .sep{color:#4a4a4a}',
    '#msmFl .in{display:flex;align-items:center;gap:.4rem;background:var(--bg-dark);border:1px solid var(--border);border-radius:6px;padding:0 .6rem;height:34px;box-sizing:border-box}',
    '#msmFl .in:focus-within{border-color:var(--accent-green)}',
    '#msmFl .in input{background:transparent;border:0;outline:0;color:var(--text);font:inherit;min-width:0;flex:1}',
    '#msmFl .ib{display:inline-flex;align-items:center;justify-content:center;gap:.35rem;height:34px;min-width:34px;padding:0 .65rem;background:transparent;border:1px solid var(--border);border-radius:6px;color:var(--text-muted);cursor:pointer;font:inherit;font-size:.82rem}',
    '#msmFl .ib:hover{color:var(--text);border-color:#4a4a4a}#msmFl .ib.r{color:var(--accent-red)}',
    '#mfBulk{display:none;align-items:center;gap:.5rem;background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:.35rem .6rem;margin-top:.75rem}',
    '#mfBulk.on{display:flex}#mfBulk .ib{height:30px}',
    '#msmFl .tbl{margin-top:.75rem}',
    '#msmFl .hd,#msmFl .fr{display:grid;grid-template-columns:40px 20px minmax(0,1fr) 96px 120px 32px;align-items:center;gap:.6rem;padding:0 .5rem}',
    '@media(max-width:640px){#msmFl .hd,#msmFl .fr{grid-template-columns:40px 20px minmax(0,1fr) 80px 32px}#msmFl .c-mod{display:none}}',
    '#msmFl .hd{font-size:.72rem;color:var(--text-muted);padding-bottom:.4rem;border-bottom:1px solid var(--border)}',
    '#msmFl .hd button{background:none;border:0;color:inherit;font:inherit;cursor:pointer;padding:0;display:inline-flex;align-items:center;gap:.2rem}',
    '#msmFl .hd button:hover,#msmFl .hd button.on{color:var(--text)}',
    '#msmFl .ck{align-self:stretch;display:flex;align-items:center;justify-content:center;margin-left:-.5rem;cursor:pointer;border-radius:6px}',
    '#msmFl .ck:hover input{border-color:#8a8a8a}',
    '#msmFl .fr{height:36px;border-bottom:1px solid #262626;cursor:pointer}',
    '#msmFl .fr:hover{background:rgba(255,255,255,.03)}#msmFl .fr.sel{background:rgba(34,197,94,.08)}',
    '#msmFl .fr .nm{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}',
    '#msmFl .fr .r,#msmFl .hd .r{text-align:right;justify-content:flex-end}',
    '#msmFl .fr .r{color:var(--text-muted);font-size:.8rem;white-space:nowrap}',
    '#msmFl .ico{display:flex;color:#7c8a9e}#msmFl .ico.d{color:#fbbf24}#msmFl .ico.z{color:#a78bfa}#msmFl .ico.up{color:var(--text-muted)}',
    '#msmFl input[type=checkbox]{-webkit-appearance:none;appearance:none;width:15px;height:15px;margin:0;cursor:pointer;border:1px solid #4a4a4a;border-radius:4px;background:transparent;display:grid;place-content:center;transition:background .1s,border-color .1s}',
    '#msmFl input[type=checkbox]:hover{border-color:#6b6b6b}',
    '#msmFl input[type=checkbox]:checked,#msmFl input[type=checkbox]:indeterminate{background:#22c55e;border-color:#22c55e}',
    '#msmFl input[type=checkbox]:checked::after{content:"";width:4px;height:8px;border:solid #0b1f10;border-width:0 2px 2px 0;transform:translateY(-1px) rotate(45deg)}',
    '#msmFl input[type=checkbox]:indeterminate::after{content:"";width:8px;height:2px;background:#0b1f10}',
    '#msmFl input[type=checkbox]:focus-visible{outline:2px solid rgba(34,197,94,.5);outline-offset:1px}',
    '#msmFl .dots{background:none;border:0;color:var(--text-muted);cursor:pointer;border-radius:4px;height:26px;width:28px;display:flex;align-items:center;justify-content:center}',
    '#msmFl .dots:hover{color:var(--text);background:rgba(255,255,255,.07)}',
    '#mfMenu{position:fixed;z-index:9999;background:#262626;border:1px solid var(--border);border-radius:8px;padding:.3rem;min-width:170px;box-shadow:0 8px 24px rgba(0,0,0,.4)}',
    '#mfMenu button{display:flex;width:100%;align-items:center;gap:.5rem;background:none;border:0;color:var(--text);font:inherit;font-size:.85rem;padding:.45rem .6rem;border-radius:5px;cursor:pointer;text-align:left}',
    '#mfMenu button:hover{background:rgba(255,255,255,.07)}#mfMenu button.r{color:var(--accent-red)}',
    '#msmFl .empty{padding:1.25rem .5rem;color:var(--text-muted)}',
    '#msmFl{position:relative}',
    '#mfDrop{display:none;position:absolute;inset:0;z-index:5;border:2px dashed var(--accent-green);border-radius:10px;background:rgba(23,23,23,.85);color:var(--accent-green);font-size:.95rem;align-items:center;justify-content:center;pointer-events:none}',
    '#msmFl.over #mfDrop{display:flex}'
  ].join('\n');
  document.head.appendChild(css);

  var P = {
    folder: '<path d="M4 6a2 2 0 0 1 2-2h4l2 2h6a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2z"/>',
    file: '<path d="M14 3v4a1 1 0 0 0 1 1h4M17 21H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h7l5 5v11a2 2 0 0 1-2 2z"/>',
    code: '<path d="M14 3v4a1 1 0 0 0 1 1h4M17 21H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h7l5 5v11a2 2 0 0 1-2 2zM10 13l-1 2l1 2M14 13l1 2l-1 2"/>',
    zip: '<path d="M6 20.7V5a2 2 0 0 1 2-2h7l5 5v11a2 2 0 0 1-2 2h-8M11 5h1M12 7h1M11 9h1M12 11h1M11 13h1v3h-1z"/>',
    up: '<path d="M12 19V5M6 11l6-6l6 6"/>',
    search: '<path d="M10 4a6 6 0 1 0 0 12a6 6 0 0 0 0-12zM21 21l-6.5-6.5"/>',
    upload: '<path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2M7 9l5-5l5 5M12 4v12"/>',
    dl: '<path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2M7 11l5 5l5-5M12 4v12"/>',
    newf: '<path d="M12 19H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h4l2 2h6a2 2 0 0 1 2 2v3M16 19h6M19 16v6"/>',
    refresh: '<path d="M20 11a8 8 0 1 0-2.3 5.7M20 4v7h-7"/>',
    trash: '<path d="M4 7h16M10 11v6M14 11v6M5 7l1 12a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2l1-12M9 7V4h6v3"/>',
    dots: '<path d="M5 12h.01M12 12h.01M19 12h.01"/>',
    edit: '<path d="M4 20h4L18.5 9.5a2.8 2.8 0 0 0-4-4L4 16v4M13.5 6.5l4 4"/>',
    rename: '<path d="M4 7V5h16v2M9 19h6M12 5v14"/>',
    extract: '<path d="M4 8v11a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1V8M3 4h18v4H3zM12 11v6M9 14l3 3l3-3"/>',
    down: '<path d="M6 9l6 6l6-6"/>', upc: '<path d="M6 15l6-6l6 6"/>'
  };
  function ic(n, s) { return '<svg width="' + (s || 16) + '" height="' + (s || 16) + '" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="' + (n === 'dots' ? 3 : 2) + '" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' + P[n] + '</svg>'; }

  var ui = document.createElement('div');
  ui.id = 'msmFl';
  ui.innerHTML =
    '<div class="row"><div class="bc" id="mfBc"></div>' +
      '<div class="in" style="margin-left:auto;flex:0 1 230px">' + ic('search').replace('<svg', '<svg style="color:var(--text-muted);flex-shrink:0"') + '<input id="mfQ" type="search" placeholder="Filter this folder" autocomplete="off"></div>' +
      '<button class="ib" id="mfUp" type="button" title="Upload files">' + ic('upload') + 'Upload</button>' +
      '<button class="ib" id="mfNew" type="button" title="New folder" aria-label="New folder">' + ic('newf') + '</button>' +
      '<button class="ib" id="mfRef" type="button" title="Refresh" aria-label="Refresh">' + ic('refresh') + '</button></div>' +
    '<div id="mfBulk"><span id="mfSelN" style="font-size:.82rem"></span>' +
      '<button class="ib" id="mfBDl" type="button">' + ic('dl') + 'Download</button>' +
      '<button class="ib r" id="mfBDel" type="button">' + ic('trash') + 'Delete</button>' +
      '<button class="ib" id="mfBClr" type="button" style="margin-left:auto;border:0">Clear</button></div>' +
    '<div class="tbl"><div class="hd"><span class="ck" id="mfAllCk"><input type="checkbox" id="mfAll" aria-label="Select all"></span><span></span>' +
      '<button type="button" data-k="name">Name</button><button type="button" data-k="size" class="r">Size</button>' +
      '<button type="button" data-k="mtime" class="r c-mod">Modified</button><span></span></div>' +
    '<div id="mfList"><div class="empty">Loading…</div></div></div>' +
    '<div id="mfDrop">Drop to upload</div>';
  oldWrap.style.display = 'none';
  sec.insertBefore(ui, oldWrap);

  var $ = function (id) { return document.getElementById(id); };
  var tok = function () { try { return localStorage.getItem('token') || ''; } catch (e) { return ''; } };
  var toast = function (t, k) { if (window.msmToast) window.msmToast(t, k); };
  var st = { path: '', files: [], sel: new Set(), sort: 'name', dir: 1, q: '' };
  try { var sv = JSON.parse(localStorage.getItem('msm_files_sort') || 'null'); if (sv) { st.sort = sv.k; st.dir = sv.d; } } catch (e) {}

  var TEXT = /\.(txt|log|json|json5|toml|cfg|conf|properties|yml|yaml|ini|md|js|zs|snbt|nbt\.txt|sh|bat|ps1|fish|csv|xml|html|css|mcmeta|lang|env|list)$/i;
  var CODE = /\.(json|json5|toml|cfg|conf|properties|yml|yaml|ini|js|zs|snbt|sh|bat|ps1|fish|xml|mcmeta)$/i;
  var ARCH = /\.(zip|jar|gz|tar|7z|rar|mrpack)$/i;
  var noExt = function (n) { return n.indexOf('.') < 1; };
  function editable(f) { return !f.is_dir && (TEXT.test(f.name) || noExt(f.name) || /^\.[^.]+$/.test(f.name)) && (f.size == null || f.size < 5 * 1048576); }
  function join(a, b) { return a ? a + '/' + b : b; }
  function fmtSize(b) { if (b == null) return ''; return b >= 1073741824 ? (b / 1073741824).toFixed(1) + ' GB' : b >= 1048576 ? (b / 1048576).toFixed(1) + ' MB' : b >= 1024 ? (b / 1024).toFixed(1) + ' KB' : b + ' B'; }
  function pad(n) { return (n < 10 ? '0' : '') + n; }
  function fmtTime(t) {
    if (!t) return '';
    var d = new Date(t * 1000), now = new Date(), s = (now - d) / 1000;
    if (s < 60) return 'just now';
    if (s < 3600) return Math.round(s / 60) + ' min ago';
    var day = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
    if (d.getTime() >= day) return 'Today ' + pad(d.getHours()) + ':' + pad(d.getMinutes());
    if (d.getTime() >= day - 86400000) return 'Yesterday ' + pad(d.getHours()) + ':' + pad(d.getMinutes());
    return d.toLocaleDateString(undefined, { day: 'numeric', month: 'short', year: d.getFullYear() === now.getFullYear() ? undefined : 'numeric' });
  }

  function crumbs() {
    var bc = $('mfBc'); bc.textContent = '';
    var parts = st.path ? st.path.split('/') : [];
    var root = document.createElement('button'); root.type = 'button';
    root.innerHTML = ic('folder'); root.appendChild(document.createTextNode(' ' + (typeof serverId !== 'undefined' ? serverId : 'server')));
    root.style.display = 'inline-flex'; root.style.alignItems = 'center'; root.style.gap = '.3rem';
    if (!parts.length) root.className = 'cur'; else root.onclick = function () { go(''); };
    bc.appendChild(root);
    parts.forEach(function (p, i) {
      var s = document.createElement('span'); s.className = 'sep'; s.textContent = '/'; bc.appendChild(s);
      var b = document.createElement('button'); b.type = 'button'; b.textContent = p;
      var to = parts.slice(0, i + 1).join('/');
      if (i === parts.length - 1) b.className = 'cur'; else b.onclick = function () { go(to); };
      bc.appendChild(b);
    });
    $('mfDrop').textContent = 'Drop files or folders here to upload into ' + (parts.length ? parts[parts.length - 1] : 'the server folder');
  }

  function sorted() {
    var q = st.q.toLowerCase(), k = st.sort, d = st.dir;
    return st.files.filter(function (f) { return !q || f.name.toLowerCase().indexOf(q) > -1; }).sort(function (a, b) {
      if (a.is_dir !== b.is_dir) return a.is_dir ? -1 : 1;
      var x, y;
      if (k === 'size') { x = a.is_dir ? (a.count || 0) : (a.size || 0); y = b.is_dir ? (b.count || 0) : (b.size || 0); }
      else if (k === 'mtime') { x = a.mtime || 0; y = b.mtime || 0; }
      else return d * a.name.localeCompare(b.name, undefined, { numeric: true, sensitivity: 'base' });
      return d * (x - y) || a.name.localeCompare(b.name);
    });
  }

  function render() {
    crumbs();
    Array.prototype.forEach.call(ui.querySelectorAll('.hd button'), function (b) {
      var on = b.getAttribute('data-k') === st.sort;
      b.classList.toggle('on', on);
      b.textContent = { name: 'Name', size: 'Size', mtime: 'Modified' }[b.getAttribute('data-k')];
      if (on) b.insertAdjacentHTML('beforeend', ic(st.dir > 0 ? 'down' : 'upc', 12));
    });
    var list = $('mfList'); list.textContent = '';
    var frag = document.createDocumentFragment();
    if (st.path) {
      var up = row({ name: '..', is_dir: true, up: true });
      frag.appendChild(up);
    }
    var fs = sorted();
    fs.forEach(function (f) { frag.appendChild(row(f)); });
    if (!fs.length) {
      var e = document.createElement('div'); e.className = 'empty';
      e.textContent = st.q ? 'Nothing here matches "' + st.q + '".' : 'This folder is empty. Drop files below to upload.';
      frag.appendChild(e);
    }
    list.appendChild(frag);
    selUI();
  }

  function row(f) {
    var full = f.up ? st.path.split('/').slice(0, -1).join('/') : join(st.path, f.name);
    var r = document.createElement('div'); r.className = 'fr' + (st.sel.has(full) && !f.up ? ' sel' : '');
    var cb = document.createElement('input'); cb.type = 'checkbox'; cb.setAttribute('aria-label', 'Select ' + f.name);
    if (f.up) cb.style.visibility = 'hidden'; else cb.checked = st.sel.has(full);
    cb.onclick = function (e) { e.stopPropagation(); if (cb.checked) st.sel.add(full); else st.sel.delete(full); r.classList.toggle('sel', cb.checked); selUI(); };
    var ico = document.createElement('span');
    var kind = f.up ? 'up' : f.is_dir ? 'folder' : ARCH.test(f.name) ? 'zip' : CODE.test(f.name) ? 'code' : 'file';
    ico.className = 'ico' + (f.up ? ' up' : f.is_dir ? ' d' : kind === 'zip' ? ' z' : ''); ico.innerHTML = ic(kind);
    var nm = document.createElement('span'); nm.className = 'nm'; nm.textContent = f.up ? '.. up one folder' : f.name; nm.title = f.up ? '' : f.name;
    if (f.up) nm.style.color = 'var(--text-muted)';
    var sz = document.createElement('span'); sz.className = 'r';
    sz.textContent = f.up ? '' : f.is_dir ? (f.count == null ? '' : f.count >= 10000 ? '10,000+ items' : f.count + (f.count === 1 ? ' item' : ' items')) : fmtSize(f.size);
    var md = document.createElement('span'); md.className = 'r c-mod'; md.textContent = f.up ? '' : fmtTime(f.mtime);
    var dt = document.createElement('span');
    if (!f.up) {
      var b = document.createElement('button'); b.type = 'button'; b.className = 'dots'; b.setAttribute('aria-label', 'Actions for ' + f.name); b.innerHTML = ic('dots');
      b.onclick = function (e) { e.stopPropagation(); menu(b, f, full); };
      dt.appendChild(b);
    }
    var ck = document.createElement('span'); ck.className = 'ck'; ck.appendChild(cb);
    ck.onclick = function (e) { e.stopPropagation(); if (f.up || e.target === cb) return; cb.click(); };
    r.appendChild(ck); r.appendChild(ico); r.appendChild(nm); r.appendChild(sz); r.appendChild(md); r.appendChild(dt);
    r.onclick = function () {
      if (f.is_dir) go(full);
      else if (editable(f)) window.openFileModal(full);
      else menu(r.querySelector('.dots'), f, full);
    };
    return r;
  }

  function selUI() {
    var n = st.sel.size;
    $('mfBulk').classList.toggle('on', n > 0);
    $('mfSelN').textContent = n + ' selected';
    var vis = sorted().length;
    $('mfAll').checked = n > 0 && n >= vis;
    $('mfAll').indeterminate = n > 0 && n < vis;
  }

  // ---- menu
  function closeMenu() { var m = $('mfMenu'); if (m) m.remove(); document.removeEventListener('click', closeMenu, true); }
  function menu(anchor, f, full) {
    closeMenu();
    var m = document.createElement('div'); m.id = 'mfMenu'; m.setAttribute('role', 'menu');
    function item(icon, label, fn, cls) {
      var b = document.createElement('button'); b.type = 'button'; b.setAttribute('role', 'menuitem'); if (cls) b.className = cls;
      b.innerHTML = ic(icon); b.appendChild(document.createTextNode(label));
      b.onclick = function (e) { e.stopPropagation(); closeMenu(); fn(); };
      m.appendChild(b);
    }
    if (f.is_dir) item('folder', 'Open', function () { go(full); });
    if (editable(f)) item('edit', 'Edit', function () { window.openFileModal(full); });
    item('dl', f.is_dir ? 'Download as zip' : 'Download', function () { f.is_dir ? zipDl([full], f.name + '.zip') : dl(full, f.name); });
    item('rename', 'Rename', function () { rename(f, full); });
    if (/\.zip$/i.test(f.name)) item('extract', 'Extract here', function () { extract(full); });
    item('trash', 'Delete', function () { del([full]); }, 'r');
    document.body.appendChild(m);
    var r = anchor.getBoundingClientRect(), mh = m.offsetHeight, mw = m.offsetWidth;
    var top = r.bottom + 4; if (top + mh > window.innerHeight - 8) top = Math.max(8, r.top - mh - 4);
    m.style.top = top + 'px'; m.style.left = Math.max(8, Math.min(r.right - mw, window.innerWidth - mw - 8)) + 'px';
    setTimeout(function () { document.addEventListener('click', closeMenu, true); }, 0);
    var first = m.querySelector('button'); if (first) first.focus();
  }
  document.addEventListener('keydown', function (e) { if (e.key === 'Escape') closeMenu(); });

  // ---- actions
  function dl(full, name) {
    var a = document.createElement('a');
    a.href = '/servers/' + encodeURIComponent(serverId) + '/download/' + encodeURIComponent(full);
    a.setAttribute('download', name); document.body.appendChild(a); a.click(); a.remove();
  }
  async function zipDl(paths, name) {
    toast('Preparing ' + name + '…');
    try {
      var r = await fetch('/servers/' + encodeURIComponent(serverId) + '/files/zip', { method: 'POST', headers: { Authorization: 'Bearer ' + tok(), 'Content-Type': 'application/json' }, body: JSON.stringify({ paths: paths }) });
      if (!r.ok) { var d = {}; try { d = await r.json(); } catch (e) {} throw new Error(d.error || 'HTTP ' + r.status); }
      var blob = await r.blob(), a = document.createElement('a');
      a.href = URL.createObjectURL(blob); a.download = name; document.body.appendChild(a); a.click(); a.remove();
      setTimeout(function () { URL.revokeObjectURL(a.href); }, 5000);
    } catch (e) { toast("Couldn't download: " + e.message, 'error'); }
  }
  async function rename(f, full) {
    var name = window.prompt('New name for ' + f.name, f.name);
    if (!name || name === f.name) return;
    try {
      var r = await fetch('/servers/' + encodeURIComponent(serverId) + '/files/rename', { method: 'POST', headers: { Authorization: 'Bearer ' + tok(), 'Content-Type': 'application/json' }, body: JSON.stringify({ from: full, to: name.trim() }) });
      var d = {}; try { d = await r.json(); } catch (e) {}
      if (!r.ok) throw new Error(d.error || 'HTTP ' + r.status);
      toast('Renamed to ' + name.trim()); load();
    } catch (e) { toast("Couldn't rename: " + e.message, 'error'); }
  }
  async function extract(full) {
    toast('Extracting…');
    try {
      var r = await apiFetch('/servers/' + serverId + '/extract-zip', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ filename: full }) });
      var d = {}; try { d = await r.json(); } catch (e) {}
      if (!r.ok) throw new Error(d.error || 'HTTP ' + r.status);
      toast('Extracted'); load();
    } catch (e) { toast("Couldn't extract: " + e.message, 'error'); }
  }
  async function del(paths) {
    var one = paths.length === 1, name = paths[0].split('/').pop();
    var isDir = one && st.files.some(function (f) { return f.name === name && f.is_dir; });
    var ok = await window.msmConfirm({
      title: one ? 'Delete ' + name + '?' : 'Delete ' + paths.length + ' items?',
      message: (one ? (isDir ? 'This folder and everything in it' : 'This file') : paths.slice(0, 6).map(function (p) { return p.split('/').pop(); }).join(', ') + (paths.length > 6 ? ' and ' + (paths.length - 6) + ' more' : '')) + (one ? ' is deleted for good.' : ' are deleted for good.'),
      confirmText: 'Delete', danger: true
    });
    if (!ok) return;
    var failed = 0;
    for (var i = 0; i < paths.length; i++) {
      try { var r = await apiFetch('/servers/' + serverId + '/file/' + encodeURIComponent(paths[i]), { method: 'DELETE' }); if (!r.ok) failed++; else st.sel.delete(paths[i]); }
      catch (e) { failed++; }
    }
    toast(failed ? "Couldn't delete " + failed + ' of ' + paths.length : (one ? 'Deleted ' + name : 'Deleted ' + paths.length + ' items'), failed ? 'error' : undefined);
    await load();
    setTimeout(load, 1000);
  }


  // ---- uploads (own pipeline so we can show progress and always refresh after)
  // Files go up as-is (no base64), streamed to disk by the panel, 4 at a time.
  async function uploadOne(base, it) {
    var url = '/servers/' + serverId + '/upload-raw?path=' + encodeURIComponent(join(base, it.rel));
    for (var attempt = 0; attempt < 2; attempt++) {
      try {
        var r = await apiFetch(url, { method: 'POST', headers: { 'Content-Type': 'application/octet-stream' }, body: it.file });
        if (r.ok) return null;
        var d = {}; try { d = await r.json(); } catch (e) {}
        if (r.status === 413) return 'refused by the web server (file too big for its settings)';
        if (r.status < 500 || r.status === 507) return d.error || 'HTTP ' + r.status;   // no point retrying
        if (attempt) return d.error || 'HTTP ' + r.status;
      } catch (e) { if (attempt) return e.message || 'network error'; }
    }
    return 'failed';
  }
  async function uploadList(items) {           // items: [{file, rel}]
    if (!items.length) return;
    var base = st.path, ok = 0, done = 0, failed = [], next = 0;
    var total = items.reduce(function (s, it) { return s + (it.file.size || 0); }, 0), sent = 0;
    function mb(n) { return n >= 1073741824 ? (n / 1073741824).toFixed(1) + ' GB' : Math.max(0.1, n / 1048576).toFixed(1) + ' MB'; }
    async function worker() {
      while (next < items.length) {
        var it = items[next++];
        toast('Uploading ' + (done + 1) + ' of ' + items.length + ' · ' + mb(sent) + ' of ' + mb(total) + ' · ' + it.rel);
        var err = await uploadOne(base, it);
        done++; sent += it.file.size || 0;
        if (err) failed.push(it.rel + ' (' + err + ')'); else ok++;
        if (st.path === base && done % 25 === 0) load();
      }
    }
    var workers = [];
    for (var w = 0; w < Math.min(4, items.length); w++) workers.push(worker());
    await Promise.all(workers);
    if (failed.length) {
      toast('Uploaded ' + ok + ' of ' + items.length + ' · ' + failed.length + ' failed', 'error');
      if (typeof window.msmConfirm === 'function') {
        window.msmConfirm({
          title: failed.length + ' of ' + items.length + ' files did not upload',
          message: failed.slice(0, 12).join(', ') + (failed.length > 12 ? ' and ' + (failed.length - 12) + ' more' : '') + '. Drop the same files again to retry; files already there are replaced.',
          confirmText: 'OK', cancelText: 'Close', danger: true
        });
      }
    } else {
      toast('Uploaded ' + (ok === 1 ? items[0].rel : ok + ' files') + ' · ' + mb(total));
    }
    await load();
    setTimeout(load, 1200);
  }
  function walk(entry, prefix, out) {
    return new Promise(function (res) {
      if (entry.isFile) { entry.file(function (f) { out.push({ file: f, rel: prefix + f.name }); res(); }, function () { res(); }); }
      else if (entry.isDirectory) {
        var rd = entry.createReader(), all = [];
        (function more() {
          rd.readEntries(async function (ents) {
            if (!ents.length) { for (var i = 0; i < all.length; i++) await walk(all[i], prefix + entry.name + '/', out); res(); }
            else { all = all.concat(Array.prototype.slice.call(ents)); more(); }
          }, function () { res(); });
        })();
      } else res();
    });
  }
  var picker = document.createElement('input'); picker.type = 'file'; picker.multiple = true; picker.style.display = 'none';
  picker.addEventListener('change', function () {
    var items = Array.prototype.map.call(picker.files || [], function (f) { return { file: f, rel: f.name }; });
    picker.value = '';
    uploadList(items);
  });
  ui.appendChild(picker);

  // ---- loading
  async function load() {
    try {
      var r = await fetch('/servers/' + encodeURIComponent(serverId) + '/files/list' + (st.path ? '?path=' + encodeURIComponent(st.path) : ''), { headers: { Authorization: 'Bearer ' + tok() }, cache: 'no-store' });
      if (r.ok) { st.files = (await r.json()).files || []; }
      else {
        // fall back to the panel's own list (no sizes/dates)
        var r2 = await apiFetch('/servers/' + serverId + '/files' + (st.path ? '?path=' + encodeURIComponent(st.path) : ''));
        if (!r2.ok) { $('mfList').innerHTML = '<div class="empty"></div>'; $('mfList').firstChild.textContent = "Couldn't open this folder."; return; }
        st.files = (await r2.json()).files || [];
      }
      render();
    } catch (e) { console.error('Failed to load files:', e); }
  }
  function go(p) { st.path = p || ''; setCP(st.path); st.sel.clear(); st.q = ''; $('mfQ').value = ''; load(); }

  // ---- wiring
  ui.querySelector('.hd').addEventListener('click', function (e) {
    var b = e.target.closest('button[data-k]'); if (!b) return;
    var k = b.getAttribute('data-k');
    if (st.sort === k) st.dir = -st.dir; else { st.sort = k; st.dir = k === 'name' ? 1 : -1; }
    try { localStorage.setItem('msm_files_sort', JSON.stringify({ k: st.sort, d: st.dir })); } catch (e2) {}
    render();
  });
  $('mfAllCk').addEventListener('click', function (e) { if (e.target.id !== 'mfAll') $('mfAll').click(); });
  $('mfAll').addEventListener('click', function () {
    var vis = sorted();
    if (this.checked) vis.forEach(function (f) { st.sel.add(join(st.path, f.name)); }); else st.sel.clear();
    render();
  });
  var qT; $('mfQ').addEventListener('input', function () { var v = this.value; clearTimeout(qT); qT = setTimeout(function () { st.q = v; render(); }, 120); });
  $('mfRef').addEventListener('click', load);
  $('mfUp').addEventListener('click', function () { picker.click(); });
  $('mfNew').addEventListener('click', function () { setCP(st.path); window.createFolder(); });
  $('mfBClr').addEventListener('click', function () { st.sel.clear(); render(); });
  $('mfBDel').addEventListener('click', function () { del(Array.from(st.sel)); });
  $('mfBDl').addEventListener('click', function () {
    var p = Array.from(st.sel);
    var only = p.length === 1 && st.files.filter(function (f) { return join(st.path, f.name) === p[0] && !f.is_dir; })[0];
    if (only) dl(p[0], only.name);
    else zipDl(p, (st.path ? st.path.split('/').pop() : serverId) + '-files.zip');
  });
  // drag & drop anywhere on the tab → panel's uploader (it reads currentPath)
  ['dragenter', 'dragover'].forEach(function (t) { ui.addEventListener(t, function (e) { if (e.dataTransfer && Array.prototype.indexOf.call(e.dataTransfer.types || [], 'Files') > -1) { e.preventDefault(); ui.classList.add('over'); } }); });
  ui.addEventListener('dragleave', function (e) { if (!ui.contains(e.relatedTarget)) ui.classList.remove('over'); });
  ui.addEventListener('drop', async function (e) {
    ui.classList.remove('over');
    if (!e.dataTransfer) return;
    e.preventDefault();
    var out = [], ents = [];
    Array.prototype.forEach.call(e.dataTransfer.items || [], function (it) { var en = it.webkitGetAsEntry && it.webkitGetAsEntry(); if (en) ents.push(en); });
    if (ents.length) { for (var i = 0; i < ents.length; i++) await walk(ents[i], '', out); }
    else Array.prototype.forEach.call(e.dataTransfer.files || [], function (f) { out.push({ file: f, rel: f.name }); });
    uploadList(out);
  });

  // the panel calls loadFiles(path) after uploads / new folder / save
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
  window.loadFiles = function (p) { if (p !== undefined && p !== st.path) { st.path = p || ''; st.sel.clear(); } setCP(st.path); return lazyLoad(); };
  var lazyLoad = whenOpen(load);

  st.path = getCP() || '';
  // the panel's start-up code calls this for us; load here only if that already happened
  if (document.readyState !== 'loading') lazyLoad();
})();
