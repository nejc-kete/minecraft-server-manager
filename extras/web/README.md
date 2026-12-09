# Minepanel web add-ons

Browser scripts that improve the panel's pages (v0.0.84) without changing the
Rust code. On the server they live in `/var/www/msm-ui/` and are loaded at the
end of every page.

- `perf.js` – pauses polling in hidden tabs and when the Terminal tab is closed, hides the Schedule tab and Templates link, letter avatars
- `confirm.js` – styled confirm dialogs and toasts
- `create-dialog.js` – better Create Server dialog
- `servers-list.js` – compact server rows, bulk actions, port-clash warning, dashboard bar colours
- `install-progress.js` – modpack install window and bottom-left progress card
- `console-colors.js` – coloured console with incremental rendering
- `update-scheduler.js`, `version-install.js` – modpack update schedule and version installs with progress
- `cpu-fix.js` – CPU as a share of the whole machine, shared polling requests, uptime fixes
- `config-page.js`, `logs-page.js`, `backup-page.js`, `files-page.js`, `players-page.js` – reworked server tabs
- `settings-page.js`, `profile-page.js`, `users-page.js` – reworked settings panes
- `login-2fa.js` – authenticator-code step on the login page
- `vendor/qrcode.js` – QR code generator (MIT, Kazuhiko Arase) for 2FA setup

Some add-ons call a helper service at `/__msm/api/` (scheduled updates, 2FA,
file sizes, player info). It is not part of this repository; without it those
parts fall back to the panel's own data or show an error.
