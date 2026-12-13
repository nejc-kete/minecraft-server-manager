/* Shared helpers for the panel's page scripts (loaded first on every page).
 *   msm.token()          the stored login token ('cookie' = the session cookie signs in)
 *   msm.el(tag, cls, t)  new element with a class and text (text only, never HTML)
 *   msm.pad(n)           two digits: 7 -> "07"
 *   msm.ago(when, cap)   "just now", "5 min ago", "2 hours ago", "3 days ago";
 *                        when = Date, milliseconds or an ISO date; '' if unknown;
 *                        cap = start with a capital letter
 */
(function () {
  'use strict';
  window.msm = {
    token: function () { try { return localStorage.getItem('token') || ''; } catch (e) { return ''; } },
    el: function (tag, cls, text) {
      var e = document.createElement(tag);
      if (cls) e.className = cls;
      if (text != null) e.textContent = text;
      return e;
    },
    pad: function (n) { return String(n).padStart(2, '0'); },
    ago: function (when, cap) {
      var t = when instanceof Date ? when.getTime() : typeof when === 'string' ? Date.parse(when) : when;
      if (!t) return '';
      var s = (Date.now() - t) / 1000, out;
      if (s < 60) out = 'just now';
      else if (s < 3600) out = Math.round(s / 60) + ' min ago';
      else if (s < 86400) { var h = Math.round(s / 3600); out = h + (h === 1 ? ' hour ago' : ' hours ago'); }
      else { var d = Math.round(s / 86400); out = d + (d === 1 ? ' day ago' : ' days ago'); }
      return cap ? out.charAt(0).toUpperCase() + out.slice(1) : out;
    }
  };
})();
