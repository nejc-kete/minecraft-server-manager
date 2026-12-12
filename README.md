# Minepanel

A web panel for running Minecraft servers on your own Linux machine. One Rust
program (Actix-web) that starts and watches the servers, installs modpacks, and
keeps itself and the machine up to date.

## Features

**Servers**
- Create Vanilla, Paper, Fabric, Forge and NeoForge servers, or install a
  CurseForge modpack; import and export servers as zip files
- Start, stop and restart; live console with colours; crash detection with
  automatic restart; start chosen servers when the machine boots
- Files tab (sizes, dates, rename, upload, download several files as a zip),
  Players tab (online, last seen, whitelist, ops, bans), Config tab (common
  `server.properties` settings and the modpack's memory), Logs tab
- Backups on a schedule or by hand, with labels such as "Before update to …";
  restore and delete. Scheduled backups are skipped when nobody has played since
  the last one
- Modpack updates: check and install on a schedule in your own time zone, wait
  while players are online, warn them in chat, back up first and start the
  server again afterwards; or install any version (upgrade or downgrade) by hand
- Server options: stop the server when nobody is playing, recommended Java
  settings (Aikar's flags), a warning when the memory limits add up to more than
  the machine has, and freeing a stopped server's files from memory
- Per-server CPU and memory, machine CPU, memory and disk

**Accounts and security**
- Roles: admin, user (operator) and viewer, enforced by the panel itself
- Two-factor sign-in (authenticator app codes) with a lockout after 10 wrong
  codes; passwords of at least 10 characters, stored with Argon2id
- Activity log: who did what, when, from which address
- With the extras installer: HTTPS through nginx, security headers, sign-in rate
  limit, an optional country allow-list, and a systemd sandbox for the panel

**Upkeep**
- The panel updates itself from GitHub Releases. Downloads are checked against
  their published SHA-256, and an automatic install waits until nobody is
  playing, then starts the servers that were running
- Automatic Linux security updates (Debian's unattended-upgrades) with an
  optional nightly restart window that also waits for empty servers
- Memory cache cleaner: frees backups, logs and update downloads from the page
  cache, and the game files of servers that aren't running

## Install (Debian / Ubuntu)

One line, on the server:

```bash
curl -fsSL https://raw.githubusercontent.com/nejc-kete/minecraft-server-manager/main/scripts/bootstrap.sh | sudo bash
```

It downloads the newest release's installer, checks it against the SHA-256
published with it (and stops if it doesn't match), and runs it. Installer
options go between `sudo` and `bash`, for example
`| sudo MSM_ALLOW_COUNTRIES="SI" bash`.

Or by hand: download `minepanel-installer-<version>.zip` from the
[latest release](https://github.com/nejc-kete/minecraft-server-manager/releases/latest)
and run its installer:

```bash
unzip minepanel-installer-0.1.1.zip -d minepanel && cd minepanel
sudo bash scripts/install.sh
```

`scripts/install.sh` installs the panel and then runs `scripts/install-extras.sh`:

| Step | What it does |
|---|---|
| Panel | Java 8, 11, 17 and 21, the `mcmanager` service account (no login), `/opt/mc-web-manager`, the systemd service, start on boot |
| Extras | nginx with HTTPS on port 443 (its own certificate authority), the web page add-ons, a firewall rule that keeps the panel's own port (8081) local, the service sandbox, the country allow-list, automatic Linux updates (off until switched on) |

Installer options (environment variables):

| Variable | Effect |
|---|---|
| `MSM_SKIP_EXTRAS=1` | Install only the panel (plain HTTP on port 8081, no nginx) |
| `MSM_ALLOW_COUNTRIES="SI"` | Allow the web panel only from these countries (plus local networks), e.g. `"SI HR AT"` |
| `MSM_AUTO_UPDATES=1` | Turn automatic Linux updates on right away |
| `MC_BINARY_URL=…` | Download the panel program from this address instead of using the one in the zip |
| `MSM_KEEP_RUST=1` | When building from source, keep the Rust toolchain the installer installed |

Run the extras again after updating to a new release, to get its page and
web-server changes: `sudo bash scripts/install-extras.sh`. Remove them with
`sudo bash scripts/install-extras.sh --uninstall` (the panel stays).

`scripts/bootstrap.sh` can also install a zip from elsewhere:
`MC_INSTALL_URL=<address> MC_INSTALL_SHA256=<its SHA-256>` (the checksum is
checked when given).

### First sign-in

Open `https://<server>/`. To remove the browser's certificate warning, download
`https://<server>/__msm/minepanel-ca.crt` and add it to your computer's trusted
root certificates.

Sign in as `admin`. The first password is random and saved only in
`/opt/mc-web-manager/initial_admin_password.txt` (readable only by the panel):

```bash
sudo cat /opt/mc-web-manager/initial_admin_password.txt
```

Change it in Profile, turn on two-factor login there, then delete the file. To
choose the first password yourself, set `MC_ADMIN_PASSWORD` before the first
start.

**Locked out?** Stop the service, delete `/opt/mc-web-manager/users.json` and
`totp.json`, and start it again: a new `admin` password is created (all other
accounts are removed).

## Roles

Accounts are created by an admin; there is no sign-up.

| | admin | user | viewer |
|---|---|---|---|
| See servers, stats, console, logs, players | yes | yes | yes |
| Start, stop, restart, send console commands, make a backup | yes | yes | no |
| Files, config, backups (restore, delete, download), modpack updates | yes | no | no |
| Create, import, export and delete servers | yes | no | no |
| Settings (panel, Linux updates, cache, CurseForge key), users | yes | no | no |
| Own password, display name, avatar, two-factor login | yes | yes | yes |

Files and configs are admin-only because editing a server's files or start
command is the same as running programs on the machine. Roles apply to all
servers.

## Sign-in and sessions

- Sessions last 7 days. The browser keeps the session in an `HttpOnly`,
  `SameSite=Lax` cookie (`Secure` behind HTTPS); scripts can send
  `Authorization: Bearer <token>` instead. Changing a password or role, deleting
  a user or signing out ends that user's sessions.
- With two-factor login on, sign-in needs the password and a current code; a code
  works once. After 10 wrong codes in 15 minutes, codes for that account are
  refused for 15 minutes. Changing your password or turning 2FA off also needs a
  current code (and turning it off needs your password). An admin can turn 2FA
  off for a user who lost their phone (Settings → Users).
- Requests that change something are refused when they come from another
  website.

## Settings

- **Servers** (admin): panel version and updates, start on boot, CurseForge key
  (with a test button), Linux updates, memory cache, activity log.
- **Users** (admin): add users, change roles, reset passwords, turn off 2FA.
- **Profile** (everyone): display name, avatar, password, two-factor login.

Per server, on the server page (⋯ → **Server options**, admin):

| Option | Effect |
|---|---|
| Stop when nobody is playing | Stop the server after 10 minutes to 4 hours with nobody online |
| Recommended Java settings | Aikar's flags in `variables.txt`; applies at the next start |
| Free game files from memory after it stops | `0d:00h:00m:00s` frees them right away (default), a longer time keeps them for a quick restart, `never` always keeps them |

Per server, in the **Config** tab: `auto_start`, `autostart_delay`,
`shutdown_timeout`, `crash_detection`, `ignored_crash_codes`, log limits, memory,
Java, start command.

## Panel updates

Settings → Servers checks GitHub Releases of `nejc-kete/minecraft-server-manager`
(the newest tag is the version; its `mc-web-manager-*.zip` is the download, and its
`manifest.json` carries the SHA-256). A download that doesn't match is never
installed.

| Setting | Effect |
|---|---|
| Check for updates | Look for new versions on a timer (off on a new install) and how often |
| Install panel updates by itself | Install a new version without asking |
| Wait until nobody is playing | Hold an automatic install while players are online, posting one chat notice; after the longest wait (default 1 day) it warns in chat and goes ahead |

An install keeps the old program in `/opt/mc-web-manager/updates/` (the two
newest), stops the running servers cleanly, restarts the panel and starts them
again. To roll back:

```bash
sudo ls /opt/mc-web-manager/updates/
sudo cp /opt/mc-web-manager/updates/backup-<time>-<version> /opt/mc-web-manager/mc-web-manager
sudo systemctl restart mc-web-manager
```

Your own update source instead of GitHub: set `MC_MANAGER_UPDATE_URL`, or put the
address in `/opt/mc-web-manager/manager_update_url`. It must serve
`{"version":"0.1.0","url":"https://…/file.zip","sha256":"…"}`.

## Linux updates

Settings → Servers → **Linux updates** (admin, needs the extras):

- **Install updates automatically:** Debian's `unattended-upgrades` installs
  security and stability updates every night, plus Java from Adoptium. Java is
  never replaced while a Minecraft server runs.
- **Restart when an update needs it:** never (default) or a nightly 2-hour
  window. The restart waits until nobody is playing, then saves and stops the
  servers and starts them again afterwards.
- **Install now**, and a status line (updates waiting, restart needed, kernel).

The panel has no root rights: it may only start five fixed actions of
`minepanel-os@.service` through one sudo rule.

## Configuration

Environment variables of the panel (set in the systemd service):

| Variable | Default | Description |
|---|---|---|
| `PORT` | `8081` | Port the panel listens on |
| `MC_BIND` | `0.0.0.0` | Address to listen on; the extras set `127.0.0.1` so only nginx reaches it |
| `MC_ADMIN_PASSWORD` | random | First `admin` password, used only when `users.json` doesn't exist yet |
| `CURSEFORGE_API_KEY` | empty | CurseForge key; usually set in Settings instead (saved in `servers/api_key.txt`) |
| `MC_COOKIE_SECURE` | off | `1` adds `Secure` to the session cookie (nginx already does this) |
| `MC_MANAGER_UPDATE_URL` | empty | Your own update manifest (see Panel updates) |
| `MC_MANAGER_GITHUB_TOKEN` | empty | Token for update checks if the repository is private; also read from `manager_github_token` |
| `MC_MANAGER_ALLOW_UNVERIFIED` | off | `1` allows installing a release without a checksum |
| `RUST_LOG` | `info` | Log level |

Files in `/opt/mc-web-manager` (readable only by the panel's account):

| File | Contents |
|---|---|
| `users.json`, `totp.json` | Accounts (password hashes) and two-factor secrets |
| `servers/servers.json`, `servers/<id>/` | Server settings and server folders |
| `manager_settings.json` | Panel update and start-on-boot settings |
| `modpack_schedule.json`, `backup_labels.json` | Modpack update schedules with history, backup labels |
| `cache_settings.json`, `server_options.json` | Memory cache settings, per-server options |
| `os_updates.json` | Linux update restart window |
| `activity.log` | Activity log |

## Java

Each server picks its own Java from the Minecraft version, or the one set in its
Config tab:

| Minecraft | Java |
|---|---|
| 1.12 and older | 8 |
| 1.13 – 1.16 | 11 |
| 1.17 – 1.20.4 | 17 |
| 1.20.5 and newer | 21 |
| 26 and newer | 25 |

`/opt/mc-web-manager/switch-java.sh 8|11|17|21` (run as root) changes the
machine's default `java`; the panel doesn't need it.

## Build from source

```bash
cargo build --release
./target/release/mc-web-manager
```

Needs a current stable Rust toolchain and a C linker. `cargo test` runs the tests.

## API

All routes need a session (cookie or `Authorization: Bearer <token>`), except
`POST /login`. Most write routes are admin-only (see Roles).

| Area | Routes |
|---|---|
| Sign-in | `POST /login` (`username`, `password`, `otp`), `POST /logout` |
| Servers | `GET/POST /servers`, `GET/DELETE /servers/{id}`, `POST /servers/{id}/start\|stop\|restart\|cmd`, `GET /servers/{id}/console`, `GET /servers/{id}/stats`, `POST /servers/{id}/config`, `GET/POST /servers/{id}/options` |
| Files | `GET /servers/{id}/files/list?path=`, `GET/POST/DELETE /servers/{id}/file/{path}`, `GET /servers/{id}/download/{path}`, `POST /servers/{id}/upload\|mkdir\|extract-zip`, `POST /servers/{id}/files/rename\|zip` |
| Config, players | `GET/POST /servers/{id}/config/properties`, `GET /servers/{id}/players/info`, `GET/POST /servers/{id}/players`, `POST /servers/{id}/players/fix-ids` |
| Backups | `POST /servers/{id}/backup`, `GET /servers/{id}/backups`, `POST /servers/{id}/restore/{name}`, `DELETE /servers/{id}/backup/{name}`, `GET/POST /servers/{id}/backups/labels` |
| Modpacks | `GET /servers/{id}/update/check\|versions`, `POST /servers/{id}/update/perform`, `POST /servers/{id}/update/install/{file}`, `GET/POST /servers/{id}/update/schedule`, `POST /servers/{id}/update/schedule/run` |
| Overview | `GET /servers-overview`, `GET /servers-cpu`, `GET /system/stats` |
| Settings | `GET /settings/manager`, `POST /settings/manager/config\|check\|update`, `GET/POST /settings/cache`, `POST /settings/cache/clear`, `GET/POST /settings/os-updates`, `GET /settings/activity`, `POST /settings/api-key`, `POST /settings/api-key/test` |
| Profile | `GET/POST /settings/profile`, `POST /settings/profile/password\|avatar`, `GET /settings/profile/2fa`, `POST /settings/profile/2fa/setup\|enable\|disable` |
| Users | `GET/POST /settings/users`, `POST /settings/users/{u}/password\|role`, `POST /settings/users/{u}/2fa/reset`, `DELETE /settings/users/{u}` |

## Architecture

```
mc-web-manager (one program, runs as mcmanager)
├── Actix-web HTTP server (127.0.0.1:8081 behind nginx)
├── Built-in pages; extra page add-ons served by nginx from /var/www/msm-ui
├── JSON files for settings and accounts (no database)
├── Minecraft servers as child processes (no screen/tmux)
└── Background jobs: schedules, backups, crash checks, cache cleaning,
    panel and Linux updates, start-script permissions, leftover Java cleanup
```

## License

PolyForm Noncommercial License 1.0.0 — see [LICENSE](LICENSE).

Free for personal, educational, charitable and internal use. Commercial use
requires a paid licence from the copyright holder. This is not an OSI-approved
open-source licence.
