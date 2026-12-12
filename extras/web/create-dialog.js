/* mc-web-manager UI add-on (served by nginx, injected into /dashboard).
 * Upgrades the "Create server" dialog without changing the panel binary:
 *  - sentence-case title/labels, two-column rows (version | loader, memory | permission)
 *  - folder preview under the name (same id rule the panel uses), Enter to create
 *  - short description under Server type
 *  - optional loader version for Fabric/Forge (sent as loader_version)
 *  - memory as a whole number of GB (the G is fixed); low-disk warning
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
  var machineGb = 0; // filled from /system/stats; 0 = unknown
  var LABEL_CSS = 'display:block;margin-bottom:0.3rem;color:var(--text-muted);font-size:0.85rem;';
  var HINT_CSS = 'font-size:0.78rem;color:var(--text-muted);margin-top:0.3rem;';
  var ERR_CSS = 'font-size:0.8rem;color:var(--accent-red);margin-top:0.3rem;';

  // Same look as the panel's own server-list checkboxes (dark box, green tick).
  function addStyle() {
    if (document.getElementById('msmCreateCss')) return;
    var st = document.createElement('style');
    st.id = 'msmCreateCss';
    st.textContent =
      '#createEula{appearance:none;-webkit-appearance:none;flex:none;width:19px;height:19px;margin:0;border:2px solid var(--border);border-radius:6px;background:var(--bg-dark);cursor:pointer;position:relative;transition:border-color .15s,background .15s,box-shadow .15s,transform .1s}' +
      '#createEula:hover{border-color:var(--accent-green);background:rgba(34,197,94,.08)}' +
      '#createEula:active{transform:scale(.92)}' +
      '#createEula:checked{background:var(--accent-green);border-color:var(--accent-green);box-shadow:0 0 0 3px rgba(34,197,94,.18)}' +
      '#createEula:checked::after{content:"";position:absolute;left:5px;top:1px;width:5px;height:10px;border:solid #020617;border-width:0 2.5px 2.5px 0;transform:rotate(45deg)}' +
      '#createEula:focus-visible{outline:2px solid rgba(34,197,94,.55);outline-offset:2px}';
    document.head.appendChild(st);
  }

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
    // Memory: type a whole number, the "G" is fixed. The panel's own submit
    // reads #createMemory, so a hidden field carries "<n>G".
    var start = parseInt(mem.value, 10) || 2;
    var memWrap = el('div', 'display:flex;align-items:stretch;');
    var num = el('input', mem.style.cssText + 'border-top-right-radius:0;border-bottom-right-radius:0;min-width:0;');
    num.type = 'text';
    num.id = 'createMemoryNum';
    num.inputMode = 'numeric';
    num.autocomplete = 'off';
    num.maxLength = 3;
    num.value = String(start);
    var unit = el('span', 'display:flex;align-items:center;padding:0 0.75rem;background:var(--bg-dark);border:1px solid var(--border);border-left:none;border-radius:0 4px 4px 0;color:var(--text-muted);', 'G');
    memWrap.appendChild(num);
    memWrap.appendChild(unit);
    var hidden = el('input', '');
    hidden.type = 'hidden';
    hidden.id = 'createMemory';
    hidden.value = start + 'G';
    mem.replaceWith(memWrap);
    memWrap.insertAdjacentElement('afterend', hidden);
    var memHint = el('div', HINT_CSS, '');
    hidden.insertAdjacentElement('afterend', memHint);
    var memErr = el('div', ERR_CSS, '');
    memErr.id = 'createMemoryErr';
    memHint.insertAdjacentElement('afterend', memErr);
    num.addEventListener('input', function () {
      var digits = num.value.replace(/[^0-9]/g, '');
      if (digits !== num.value) num.value = digits;
      hidden.value = (digits ? String(parseInt(digits, 10)) : '') + 'G';
      memErr.textContent = '';
    });
    num.addEventListener('keydown', function (e) {
      if (e.key === 'Enter') { e.preventDefault(); window.submitCreateServer(); }
    });
    var row2 = el('div', 'display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:0 0.75rem;');
    memBlock.insertAdjacentElement('beforebegin', row2);
    row2.appendChild(memBlock);
    row2.appendChild(permBlock);

    // EULA checkbox (required before creating)
    var eulaBox = el('div', 'margin-bottom:1rem;');
    addStyle();
    var eulaLabel = el('label', 'display:inline-flex;gap:0.6rem;align-items:center;font-size:0.9rem;color:var(--text);cursor:pointer;');
    var eula = el('input', '');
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
        if (s.memory_total_gb) {
          machineGb = Number(s.memory_total_gb);
          memHint.textContent = 'This machine has ' + machineGb.toFixed(1) + ' GB.';
        }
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
      var memNum = document.getElementById('createMemoryNum');
      if (memNum) {
        var memErr = document.getElementById('createMemoryErr');
        var gb = parseInt(memNum.value, 10);
        var msg = '';
        if (!gb || gb < 1) msg = 'Enter the memory in GB, for example 4.';
        else if (machineGb && gb > Math.floor(machineGb)) msg = 'This machine only has ' + machineGb.toFixed(1) + ' GB. Enter ' + Math.floor(machineGb) + ' or less.';
        if (msg) {
          if (memErr) memErr.textContent = msg;
          memNum.focus();
          return;
        }
        document.getElementById('createMemory').value = gb + 'G';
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
