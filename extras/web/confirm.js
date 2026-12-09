/* mc-web-manager UI add-on: themed confirm dialog + toasts (served by nginx).
 * window.msmConfirm({title, message, confirmText, danger, requireText}) -> Promise<boolean>
 * window.msmToast(text, kind)  kind: 'ok' | 'error'
 * Replaces the browser's confirm()/alert() popups for deleting servers:
 *  - server page "Delete" button (deleteServer)
 *  - "Delete…" in a server row's ⋯ menu on the dashboard
 *  (the bulk "Delete…" in servers-list.js also uses msmConfirm)
 */
(function () {
  'use strict';
  if (window.msmConfirm) return;

  var css = document.createElement('style');
  css.textContent = [
    '.msm-ov{position:fixed;inset:0;background:rgba(0,0,0,.6);display:flex;align-items:center;justify-content:center;z-index:10000;padding:1rem;animation:msmFade .12s ease-out}',
    '.msm-dlg{background:#222222;border:1px solid #383838;border-radius:12px;width:100%;max-width:420px;padding:1.4rem 1.5rem 1.2rem;color:#f2f2f2;box-shadow:0 20px 50px rgba(0,0,0,.5);animation:msmPop .14s ease-out}',
    '.msm-dlg h3{margin:0 0 .5rem;font-size:1.1rem;display:flex;align-items:center;gap:.6rem}',
    '.msm-dlg .msm-ic{width:32px;height:32px;border-radius:50%;display:grid;place-items:center;flex:none;background:rgba(239,68,68,.12);color:#ef4444}',
    '.msm-dlg .msm-ic.ok{background:rgba(34,197,94,.12);color:#22c55e}',
    '.msm-dlg p{margin:0 0 1rem;color:#b5b5b5;font-size:.9rem;line-height:1.5}',
    '.msm-dlg p b{color:#f2f2f2}',
    '.msm-dlg label{display:block;font-size:.8rem;color:#9b9b9b;margin-bottom:.35rem}',
    '.msm-dlg label code{color:#f2f2f2;background:#171717;border:1px solid #383838;border-radius:4px;padding:0 .3rem;font-size:.8rem}',
    '.msm-dlg input{width:100%;box-sizing:border-box;padding:.55rem .65rem;background:#171717;border:1px solid #383838;border-radius:6px;color:#f2f2f2;font-size:.9rem;margin-bottom:1rem;outline:none}',
    '.msm-dlg input:focus{border-color:#22c55e}',
    '.msm-acts{display:flex;justify-content:flex-end;gap:.5rem}',
    '.msm-acts button{border-radius:6px;padding:.5rem 1rem;font-size:.88rem;font-weight:600;cursor:pointer;border:1px solid transparent}',
    '.msm-cancel{background:rgba(34,197,94,.08);color:#22c55e;border-color:rgba(34,197,94,.45)!important}',
    '.msm-cancel:hover{background:rgba(34,197,94,.16)}',
    '.msm-go{background:#22c55e;color:#06260f}',
    '.msm-go.danger{background:#ef4444;color:#fff}',
    '.msm-go:disabled{opacity:.4;cursor:not-allowed}',
    '.msm-toasts{position:fixed;right:1rem;bottom:1rem;display:flex;flex-direction:column;gap:.5rem;z-index:10001}',
    '.msm-toast{background:#222222;border:1px solid #383838;border-left:3px solid #22c55e;color:#f2f2f2;padding:.65rem .9rem;border-radius:6px;font-size:.88rem;box-shadow:0 8px 24px rgba(0,0,0,.4);animation:msmPop .14s ease-out;max-width:360px}',
    '.msm-toast.error{border-left-color:#ef4444}',
    '@keyframes msmFade{from{opacity:0}to{opacity:1}}',
    '@keyframes msmPop{from{opacity:0;transform:translateY(6px) scale(.98)}to{opacity:1;transform:none}}'
  ].join('\n');
  document.head.appendChild(css);

  var TRASH = '<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/><path d="M10 11v6M14 11v6"/><path d="M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2"/></svg>';

  var DOWNLOAD = '<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>';
  function t(tag, cls, text) { var e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; }

  window.msmConfirm = function (o) {
    o = o || {};
    return new Promise(function (resolve) {
      var prevFocus = document.activeElement;
      var ov = t('div', 'msm-ov');
      var dlg = t('div', 'msm-dlg');
      dlg.setAttribute('role', 'alertdialog');
      dlg.setAttribute('aria-modal', 'true');
      var h = t('h3');
      var ic = t('span', 'msm-ic' + (o.danger === false ? ' ok' : ''));
      ic.innerHTML = o.danger === false ? DOWNLOAD : TRASH;
      h.appendChild(ic);
      h.appendChild(document.createTextNode(o.title || 'Are you sure?'));
      dlg.appendChild(h);
      var p = t('p');
      // message may contain one **bold** part (escaped)
      String(o.message || '').split('**').forEach(function (part, i) { p.appendChild(i % 2 ? t('b', '', part) : document.createTextNode(part)); });
      dlg.appendChild(p);
      var input = null;
      if (o.requireText) {
        var lab = t('label');
        lab.appendChild(document.createTextNode('Type '));
        lab.appendChild(t('code', '', o.requireText));
        lab.appendChild(document.createTextNode(' to confirm'));
        input = t('input');
        input.type = 'text';
        input.autocomplete = 'off';
        input.spellcheck = false;
        input.setAttribute('aria-label', 'Type ' + o.requireText + ' to confirm');
        dlg.appendChild(lab);
        dlg.appendChild(input);
      }
      var acts = t('div', 'msm-acts');
      var cancel = t('button', 'msm-cancel', o.cancelText || 'Cancel');
      var go = t('button', 'msm-go' + (o.danger === false ? '' : ' danger'), o.confirmText || 'Delete');
      cancel.type = go.type = 'button';
      acts.appendChild(cancel);
      acts.appendChild(go);
      dlg.appendChild(acts);
      ov.appendChild(dlg);
      document.body.appendChild(ov);

      function valid() { return !input || input.value.trim() === o.requireText; }
      function sync() { go.disabled = !valid(); }
      function close(v) {
        document.removeEventListener('keydown', onKey, true);
        ov.remove();
        try { if (prevFocus && prevFocus.focus) prevFocus.focus(); } catch (e) {}
        resolve(v);
      }
      function onKey(e) {
        if (e.key === 'Escape') { e.preventDefault(); close(false); }
        else if (e.key === 'Enter' && valid() && document.activeElement !== cancel) { e.preventDefault(); close(true); }
        else if (e.key === 'Tab') {
          var f = [input, cancel, go].filter(function (x) { return x && !x.disabled; });
          var i = f.indexOf(document.activeElement);
          e.preventDefault();
          f[(i + (e.shiftKey ? f.length - 1 : 1)) % f.length].focus();
        }
      }
      if (input) input.addEventListener('input', sync);
      cancel.addEventListener('click', function () { close(false); });
      go.addEventListener('click', function () { if (valid()) close(true); });
      ov.addEventListener('mousedown', function (e) { if (e.target === ov) close(false); });
      document.addEventListener('keydown', onKey, true);
      sync();
      (input || cancel).focus();
    });
  };

  var box = null;
  window.msmToast = function (text, kind) {
    if (!box || !box.isConnected) { box = t('div', 'msm-toasts'); document.body.appendChild(box); }
    var n = t('div', 'msm-toast' + (kind === 'error' ? ' error' : ''), text);
    n.setAttribute('role', 'status');
    box.appendChild(n);
    setTimeout(function () { n.remove(); }, kind === 'error' ? 7000 : 3500);
  };

  function serverName(id) {
    var s = (window._serversList || []).filter(function (x) { return x.id === id; })[0];
    return s && s.name ? s.name : id;
  }

  // Server page: replace deleteServer() (uses the page's global serverId)
  if (typeof window.deleteServer === 'function' && typeof serverId !== 'undefined') {
    window.deleteServer = async function () {
      var id = serverId;
      var ok = await window.msmConfirm({
        title: 'Delete server',
        message: 'This permanently deletes **' + id + '** and all its files, including the world. This can\'t be undone.',
        requireText: id,
        confirmText: 'Delete server'
      });
      if (!ok) return;
      try {
        var res = await apiFetch('/servers/' + encodeURIComponent(id), { method: 'DELETE' });
        if (res.ok) {
          window.msmToast('Server ' + id + ' deleted');
          setTimeout(function () { window.location.href = '/dashboard'; }, 700);
        } else {
          var d = await res.json().catch(function () { return {}; });
          window.msmToast('Couldn\'t delete server: ' + (d.error || ('HTTP ' + res.status)), 'error');
        }
      } catch (e) { window.msmToast('Couldn\'t delete server: ' + e.message, 'error'); }
    };
  }

  // Dashboard: "Delete…" in a server row (button.sc-delete inside #serversGrid)
  document.addEventListener('click', async function (e) {
    var btn = e.target.closest && e.target.closest('#serversGrid .sc-delete');
    if (!btn) return;
    e.preventDefault();
    e.stopPropagation();
    var id = btn.dataset.id;
    var menu = btn.closest('.msm-menu');
    if (menu) menu.classList.remove('open');
    var ok = await window.msmConfirm({
      title: 'Delete server',
      message: 'This permanently deletes **' + serverName(id) + '** and all its files, including the world. This can\'t be undone.',
      requireText: id,
      confirmText: 'Delete server'
    });
    if (!ok) return;
    try {
      var res = await window.apiFetch('/servers/' + encodeURIComponent(id), { method: 'DELETE' });
      if (res.ok) window.msmToast('Server ' + serverName(id) + ' deleted');
      else { var d = await res.json().catch(function () { return {}; }); window.msmToast('Couldn\'t delete server: ' + (d.error || ('HTTP ' + res.status)), 'error'); }
    } catch (err) { window.msmToast('Couldn\'t delete server: ' + err.message, 'error'); }
    if (typeof window.loadServers === 'function') window.loadServers();
  }, true);
})();
