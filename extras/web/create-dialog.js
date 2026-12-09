/* mc-web-manager UI add-on (served by nginx, injected into /dashboard).
 * Upgrades the "Create server" dialog without changing the panel binary:
 *  - sentence-case title/labels, two-column rows (version | loader, memory | permission)
 *  - folder preview under the name (same id rule the panel uses), Enter to create
 *  - short description under Server type
 *  - optional loader version for Fabric/Forge (sent as loader_version)
 *  - memory dropdown with this machine's RAM; low-disk warning
 *  - Minecraft EULA checkbox that must be ticked before creating
 */
(function () {
  'use strict';
  if (typeof window.openCreateModal !== 'function') return;

  var TYPE_DESC = {
    vanilla: 'Plain Minecraft from Mojang. No mods or plugins.',
    paper: 'Faster server that runs Bukkit/Spigot plugins.',
    fabric: 'Lightweight mod loader, good for performance mods.',
    forge: 'Classic mod loader used by most big modpacks.',
    curseforge: 'Installs a whole modpack by its CurseForge ID.',
    manual: 'Upload your own server .zip.'
  };
  var MEMORY = ['1G', '2G', '3G', '4G', '6G', '8G'];
  var LABEL_CSS = 'display:block;margin-bottom:0.3rem;color:var(--text-muted);font-size:0.85rem;';
  var HINT_CSS = 'font-size:0.78rem;color:var(--text-muted);margin-top:0.3rem;';
  var ERR_CSS = 'font-size:0.8rem;color:var(--accent-red);margin-top:0.3rem;';

  function el(tag, css, text) {
    var d = document.createElement(tag);
    if (css) d.style.cssText = css;
    if (text != null) d.textContent = text;
    return d;
  }
  function folderId(name) {
    // must match submitCreateServer(): name.trim().replace(/ /g,'-').toLowerCase()
    return name.trim().replace(/ /g, '-').toLowerCase();
  }
  function blockOf(input) { return input.closest('#createModal div[style*="margin-bottom"]') || input.parentElement; }
  function relabel(block, text) {
    var l = block && block.querySelector('label');
    if (l) { l.textContent = text; l.style.cssText = LABEL_CSS; }
  }

  function enhance() {
    var modal = document.getElementById('createModal');
    if (!modal) return;
    var name = document.getElementById('createName');
    var type = document.getElementById('createType');
    var mem = document.getElementById('createMemory');
    var perm = document.getElementById('createPermission');
    var versionField = document.getElementById('createVersionField');
    if (!name || !type || !mem || !perm || !versionField || name.dataset.msmEnhanced) return;
    name.dataset.msmEnhanced = '1';

    var title = modal.querySelector('h3');
    if (title) title.textContent = 'Create server';

    // Name: label, placeholder, folder preview, Enter to create
    var nameBlock = blockOf(name);
    relabel(nameBlock, 'Server name');
    name.placeholder = 'Survival world';
    var folder = el('div', HINT_CSS, 'Folder: servers/…');
    name.insertAdjacentElement('afterend', folder);
    name.addEventListener('input', function () {
      folder.textContent = 'Folder: servers/' + (folderId(name.value) || '…');
      nameErr.textContent = '';
    });
    name.addEventListener('keydown', function (e) {
      if (e.key === 'Enter') { e.preventDefault(); window.submitCreateServer(); }
    });
    var nameErr = el('div', ERR_CSS, '');
    nameErr.id = 'createNameErr';
    folder.insertAdjacentElement('afterend', nameErr);

    // Type: label + description
    relabel(blockOf(type), 'Server type');
    var typeDesc = el('div', HINT_CSS, '');
    type.insertAdjacentElement('afterend', typeDesc);

    // Row 1: Minecraft version | Loader version
    relabel(versionField, 'Minecraft version');
    var loaderBox = el('div', 'margin-bottom:1rem;');
    loaderBox.appendChild(el('label', LABEL_CSS, 'Loader version'));
    var lInput = el('input', name.style.cssText);
    lInput.type = 'text';
    lInput.id = 'createLoaderVersion';
    lInput.placeholder = 'Latest';
    loaderBox.appendChild(lInput);
    loaderBox.appendChild(el('div', HINT_CSS, 'Optional. Leave empty for the latest.'));
    var row1 = el('div', 'display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:0 0.75rem;');
    versionField.insertAdjacentElement('beforebegin', row1);
    row1.appendChild(versionField);
    row1.appendChild(loaderBox);

    // Row 2: Memory | Permission level
    var memBlock = blockOf(mem);
    var permBlock = blockOf(perm);
    relabel(memBlock, 'Memory');
    relabel(permBlock, 'Permission level');
    var sel = el('select', mem.style.cssText);
    sel.id = 'createMemory';
    var current = (mem.value || '2G').trim().toUpperCase();
    MEMORY.forEach(function (v) {
      var o = el('option', '', v.replace('G', ' GB'));
      o.value = v;
      if (v === current) o.selected = true;
      sel.appendChild(o);
    });
    mem.replaceWith(sel);
    var memHint = el('div', HINT_CSS, '');
    sel.insertAdjacentElement('afterend', memHint);
    var row2 = el('div', 'display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:0 0.75rem;');
    memBlock.insertAdjacentElement('beforebegin', row2);
    row2.appendChild(memBlock);
    row2.appendChild(permBlock);

    // EULA checkbox (required before creating)
    var eulaBox = el('div', 'margin-bottom:1rem;');
    var eulaLabel = el('label', 'display:flex;gap:0.5rem;align-items:flex-start;font-size:0.9rem;color:var(--text);cursor:pointer;');
    var eula = el('input', 'margin-top:0.2rem;accent-color:var(--accent-green);');
    eula.type = 'checkbox';
    eula.id = 'createEula';
    var eulaText = el('span', '');
    eulaText.appendChild(document.createTextNode('I agree to the '));
    var a = el('a', 'color:var(--accent-green);', 'Minecraft EULA');
    a.href = 'https://www.minecraft.net/en-us/eula';
    a.target = '_blank';
    a.rel = 'noopener';
    eulaText.appendChild(a);
    eulaLabel.appendChild(eula);
    eulaLabel.appendChild(eulaText);
    eulaBox.appendChild(eulaLabel);
    var eulaErr = el('div', ERR_CSS, '');
    eulaErr.id = 'createEulaErr';
    eulaBox.appendChild(eulaErr);
    eula.addEventListener('change', function () { eulaErr.textContent = ''; });

    // Low-disk warning slot
    var diskWarn = el('div', 'display:none;margin-bottom:1rem;padding:0.5rem 0.75rem;border:1px solid var(--accent-yellow);border-radius:4px;font-size:0.82rem;color:var(--accent-yellow);');

    var buttons = modal.querySelector('.btn-primary') && modal.querySelector('.btn-primary').parentElement;
    if (buttons) {
      buttons.insertAdjacentElement('beforebegin', diskWarn);
      buttons.insertAdjacentElement('beforebegin', eulaBox);
      var createBtn = buttons.querySelector('.btn-primary');
      if (createBtn) createBtn.textContent = 'Create server';
    }

    // Machine RAM + disk from the panel's own stats endpoint
    if (typeof window.apiFetch === 'function') {
      window.apiFetch('/system/stats').then(function (r) { return r.ok ? r.json() : null; }).then(function (s) {
        if (!s) return;
        if (s.memory_total_gb) memHint.textContent = 'This machine has ' + Number(s.memory_total_gb).toFixed(1) + ' GB.';
        if (s.disk_percent >= 90 && s.disk_total_gb) {
          var free = Math.max(0, s.disk_total_gb - s.disk_used_gb);
          diskWarn.textContent = 'Disk is ' + Math.round(s.disk_percent) + '% full (' + free.toFixed(1) + ' GB free). Installing a new server may fail.';
          diskWarn.style.display = 'block';
        }
      }).catch(function () {});
    }

    function update() {
      var t = type.value;
      typeDesc.textContent = TYPE_DESC[t] || '';
      var hasLoader = (t === 'fabric' || t === 'forge');
      loaderBox.style.display = hasLoader ? 'block' : 'none';
      versionField.style.gridColumn = hasLoader ? '' : '1 / -1';
    }
    type.addEventListener('change', update);
    update();
  }

  var origOpen = window.openCreateModal;
  window.openCreateModal = function () {
    var r = origOpen.apply(this, arguments);
    try { enhance(); } catch (e) { console.error('create-dialog add-on:', e); }
    return r;
  };

  // Require the EULA box and a usable name before the panel's own submit runs.
  var origSubmit = window.submitCreateServer;
  if (typeof origSubmit === 'function') {
    window.submitCreateServer = function () {
      var eula = document.getElementById('createEula');
      var name = document.getElementById('createName');
      if (name && name.dataset.msmEnhanced) {
        var nameErr = document.getElementById('createNameErr');
        if (!/[a-z0-9]/i.test(name.value)) {
          if (nameErr) nameErr.textContent = 'Enter a name with at least one letter or number.';
          name.focus();
          return;
        }
      }
      if (eula && !eula.checked) {
        var err = document.getElementById('createEulaErr');
        if (err) err.textContent = 'Agree to the Minecraft EULA to create a server.';
        return;
      }
      return origSubmit.apply(this, arguments);
    };
  }

  // Send loader_version with the create request when one was entered.
  var origApiFetch = window.apiFetch;
  if (typeof origApiFetch === 'function') {
    window.apiFetch = function (path, options) {
      try {
        if (path === '/servers' && options && String(options.method).toUpperCase() === 'POST' && typeof options.body === 'string') {
          var lv = document.getElementById('createLoaderVersion');
          var t = document.getElementById('createType');
          if (lv && t && lv.value.trim() && (t.value === 'fabric' || t.value === 'forge')) {
            var body = JSON.parse(options.body);
            body.loader_version = lv.value.trim();
            options = Object.assign({}, options, { body: JSON.stringify(body) });
          }
        }
      } catch (e) { /* never block the request */ }
      return origApiFetch.call(this, path, options);
    };
  }
})();
