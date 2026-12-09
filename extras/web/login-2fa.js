/* mc-web-manager UI add-on: two-factor step on the login page.
 * msm-updater answers /login with {need_otp:true} when the account has 2FA on;
 * this shows a 6-digit code box and sends the code with the next sign-in attempt.
 */
(function () {
  'use strict';
  var form = document.getElementById('loginForm');
  if (!form || typeof window.fetch !== 'function') return;
  var pw = document.getElementById('password');
  var wrap = document.createElement('div');
  wrap.id = 'msmOtpWrap';
  wrap.className = 'form-group';
  wrap.style.display = 'none';
  wrap.innerHTML = '<label for="msmOtp" style="display:block;font-size:.85rem;color:var(--text-muted,#9b9b9b);margin-bottom:.35rem">Authenticator code</label>' +
    '<input id="msmOtp" inputmode="numeric" autocomplete="one-time-code" maxlength="7" placeholder="123 456" ' +
    'style="width:100%;box-sizing:border-box;padding:.65rem .8rem;font-size:1.15rem;letter-spacing:.25em;text-align:center;background:var(--bg-dark,#171717);border:1px solid var(--border,#383838);border-radius:6px;color:var(--text,#e5e5e5);outline:none">';
  var anchor = pw ? (pw.closest('.form-group') || pw.parentNode) : null;
  if (anchor && anchor.parentNode) anchor.parentNode.insertBefore(wrap, anchor.nextSibling); else form.insertBefore(wrap, form.querySelector('button'));
  var otp = document.getElementById('msmOtp');
  otp.addEventListener('focus', function () { otp.style.borderColor = 'var(--accent-green,#22c55e)'; });
  otp.addEventListener('blur', function () { otp.style.borderColor = ''; });
  otp.addEventListener('input', function () {
    var d = otp.value.replace(/\D/g, '').slice(0, 6);
    otp.value = d.length > 3 ? d.slice(0, 3) + ' ' + d.slice(3) : d;
    if (d.length === 6 && typeof form.requestSubmit === 'function') form.requestSubmit();
  });

  var orig = window.fetch;
  window.fetch = function (url, opts) {
    var isLogin = typeof url === 'string' && url.split('?')[0] === '/login' && opts && String(opts.method).toUpperCase() === 'POST';
    if (isLogin && wrap.style.display !== 'none' && typeof opts.body === 'string') {
      try { var b = JSON.parse(opts.body); b.otp = otp.value.replace(/\D/g, ''); opts = Object.assign({}, opts, { body: JSON.stringify(b) }); } catch (e) {}
    }
    var p = orig.call(this, url, opts);
    if (!isLogin) return p;
    return p.then(function (res) {
      if (res.status === 401) {
        res.clone().json().then(function (d) {
          if (d && d.need_otp) { wrap.style.display = ''; otp.value = ''; setTimeout(function () { otp.focus(); }, 0); }
        }).catch(function () {});
      }
      return res;
    });
  };
})();
