/* Shared helpers for the panel's page scripts (loaded first on every page).
 *   msm.token()          the stored login token ('cookie' = the session cookie signs in)
 *   msm.el(tag, cls, t)  new element with a class and text (text only, never HTML)
 *   msm.pad(n)           two digits: 7 -> "07"
 *   msm.ago(when, cap)   "just now", "5 min ago", "2 hours ago", "3 days ago";
 *                        when = Date, milliseconds or an ISO date; '' if unknown;
 *                        cap = start with a capital letter
 *   msm.dhms(seconds)    seconds -> "1d:02h:03m:04s"
 *   msm.parseDhms(text)  "1d:02h:03m:04s" -> seconds, or null if not in that form
 *   msm.svg(paths, size, stroke)  an outline icon from 24x24 path markup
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
    },
    dhms: function (t) {
      t = Math.max(0, Math.floor(t || 0));
      var p = window.msm.pad;
      return Math.floor(t / 86400) + 'd:' + p(Math.floor(t % 86400 / 3600)) + 'h:' + p(Math.floor(t % 3600 / 60)) + 'm:' + p(t % 60) + 's';
    },
    parseDhms: function (v) {
      var m = /^\s*(\d{1,3})d\s*:\s*(\d{1,2})h\s*:\s*(\d{1,2})m\s*:\s*(\d{1,2})s\s*$/i.exec(v || '');
      if (!m || +m[2] > 23 || +m[3] > 59 || +m[4] > 59) return null;
      return +m[1] * 86400 + +m[2] * 3600 + +m[3] * 60 + +m[4];
    },
    svg: function (paths, size, stroke) {
      size = size || 16;
      return '<svg width="' + size + '" height="' + size + '" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="' + (stroke || 2) +
        '" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' + paths + '</svg>';
    }
  };
})();
