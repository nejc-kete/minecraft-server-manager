# Minepanel

A self-hosted web panel for running Minecraft servers on your own Debian or
Ubuntu machine: one Rust program that installs, starts, watches, backs up and
updates your servers and modpacks, and keeps itself up to date.

![Minepanel dashboard](docs/screenshot-dashboard.png)

## Features

- **Servers:** Vanilla, Paper, Fabric, Forge, NeoForge, or any CurseForge
  modpack (pick a version, read its changelog); import and export as zip
- **Running them:** start/stop/restart, live coloured console, crash restart,
  start on boot, stop when nobody plays, per-server CPU and memory
- **Tabs per server:** Files (upload of any size, zip download), Players
  (whitelist, ops, bans), Config, Logs, Backups (scheduled or manual, labelled)
- **Modpack updates:** on a schedule, waiting for players to leave, warning in
  chat, backing up first; keeps your world, whitelist and settings
- **Accounts:** admin / user / viewer roles, two-factor sign-in, activity log
- **Upkeep:** the panel updates itself (SHA-256 checked, waits for empty
  servers), automatic Linux security updates, memory cache cleaner
- **Secure by default:** HTTPS through nginx, panel on localhost only, systemd
  sandbox, optional country allow-list

## Requirements

- Debian 12/13 or Ubuntu Server, 64-bit x86 (amd64), with `sudo`
- RAM for your servers: about 2 GB for vanilla, 6–10 GB for big modpacks
- Ports: **443** for the panel (HTTPS) and **25565** for Minecraft, reachable
  from where you and your players connect

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/nejc-kete/minecraft-server-manager/main/scripts/bootstrap.sh | sudo bash
```

This downloads the newest release's `minepanel-installer.zip`, checks it
against its published SHA-256 (and stops if it doesn't match), then runs
`scripts/install.sh`. That installs Java 8/11/17/21/25, the `mcmanager` service
account, the panel in `/opt/mc-web-manager` with its systemd service, and then
`scripts/install-extras.sh` (nginx with HTTPS, firewall rule, sandbox).

Installer options go between `sudo` and `bash`, for example
`| sudo MSM_ALLOW_COUNTRIES="SI HR" bash`:

| Variable | Effect |
|---|---|
| `MSM_SKIP_EXTRAS=1` | Panel only: plain HTTP on port 8081, no nginx |
| `MSM_ALLOW_COUNTRIES="SI"` | Allow the web panel only from these countries (plus local networks) |
| `MSM_AUTO_UPDATES=1` | Turn automatic Linux updates on right away |
| `MC_INSTALL_URL`, `MC_INSTALL_SHA256` | Install a specific installer zip (checksum checked when given) |
| `MC_BINARY_URL` | Use the panel program from this address instead of the one in the zip |

**Manual install:** download `minepanel-installer-<version>.zip` from the
[latest release](https://github.com/nejc-kete/minecraft-server-manager/releases/latest), then:

```bash
unzip minepanel-installer-*.zip -d minepanel && cd minepanel
sudo bash scripts/install.sh
```

### First sign-in

1. Open `https://<server-address>/`. To get rid of the certificate warning,
   download `https://<server-address>/__msm/minepanel-ca.crt` and add it to your
   computer's trusted root certificates.
2. Sign in as `admin` with the random first password:

   ```bash
   sudo cat /opt/mc-web-manager/initial_admin_password.txt
   ```

3. In **Settings → Profile**, change the password and turn on two-factor
   sign-in, then delete that file. Add a CurseForge API key in
   **Settings → Servers** to install modpacks (free at console.curseforge.com).

Locked out? Stop the service, delete `/opt/mc-web-manager/users.json` and
`totp.json`, and start it again: a new `admin` password is written (other
accounts are removed).

## Updating

The panel updates itself from GitHub Releases (**Settings → Servers**): it
checks on a timer, verifies the download's SHA-256, can wait until nobody is
playing, stops the servers cleanly and starts them again. The previous program
is kept in `/opt/mc-web-manager/updates/` for rollback.

Pages ship inside the program, so updates bring them too. Only changes to the
nginx config need the extras installer again (the release notes say when):
`sudo bash scripts/install-extras.sh` (`--uninstall` removes the extras).

## Roles

| | admin | user | viewer |
|---|:-:|:-:|:-:|
| See servers, console, logs, players, stats | ✓ | ✓ | ✓ |
| Start, stop, restart, console commands, make a backup | ✓ | ✓ | |
| Files, config, restore/delete backups, modpack versions | ✓ | | |
| Create, import, export, delete servers; settings; users | ✓ | | |
| Own password, name, avatar, two-factor sign-in | ✓ | ✓ | ✓ |

Files and configs are admin-only: editing a server's files or start command is
the same as running programs on the machine.

## Configuration

Environment variables of the panel (set in its systemd service):

| Variable | Default | Description |
|---|---|---|
| `PORT` | `8081` | Port the panel listens on |
| `MC_BIND` | `0.0.0.0` | Listen address; the extras set `127.0.0.1` (only nginx reaches it) |
| `MC_ADMIN_PASSWORD` | random | First `admin` password, used only when no `users.json` exists yet |
| `CURSEFORGE_API_KEY` | empty | CurseForge key; usually set in Settings (stored in `servers/api_key.txt`) |
| `MC_COOKIE_SECURE` | off | `1` marks the session cookie `Secure` (nginx already does this) |
| `MC_MANAGER_UPDATE_URL` | GitHub | Your own update manifest: `{"version","url","sha256"}` |
| `MC_MANAGER_GITHUB_TOKEN` | empty | Token for update checks against a private repository |
| `MC_MANAGER_ALLOW_UNVERIFIED` | off | `1` allows installing an update without a checksum |

The panel keeps everything as files in its working folder
(`/opt/mc-web-manager`, readable only by `mcmanager`):

| Path | Contents |
|---|---|
| `users.json`, `totp.json` | Accounts (Argon2id hashes) and two-factor secrets |
| `servers/servers.json`, `servers/<id>/` | Server settings and the server folders (worlds, mods, backups) |
| `manager_settings.json`, `cache_settings.json`, `server_options.json` | Panel, cache cleaner and per-server options |
| `modpack_schedule.json`, `backup_labels.json`, `os_updates.json` | Update schedules, backup labels, Linux restart window |
| `activity.log` | Who changed what, when and from where |

Each server picks its Java from the Minecraft version (8 for 1.12 and older,
11 up to 1.16, 17 up to 1.20.4, 21 for 1.20.5+, 25 for 26+), or the one set
in its Config tab.

## Architecture

```mermaid
flowchart LR
    B[Browser] -- HTTPS 443 --> N[nginx<br/>TLS, headers, sign-in rate limit,<br/>country allow-list]
    N -- 127.0.0.1:8081 --> P[mc-web-manager<br/>Rust / Actix-web, user mcmanager]
    P --> F[(JSON files<br/>/opt/mc-web-manager)]
    P --> S[Minecraft servers<br/>child processes, port 25565]
    P -- downloads --> E[CurseForge, Mojang,<br/>Paper, Fabric, Forge]
    P -- releases + SHA-256 --> G[GitHub Releases]
    P -- sudo, fixed actions --> O[minepanel-os helper<br/>Linux updates, reboots]
    Players -- 25565 --> S
```

```
src/
  main.rs              routes, servers, installs, backups, updates, server page
  frontend.rs          login and dashboard pages, shared CSS and JS
  webui.rs             serves the page scripts (built in) at /ui/
  maintenance.rs       cache cleaner, idle stop, server options
  modpack_schedule.rs  scheduled modpack updates
  twofa.rs             two-factor sign-in
  os_updates.rs, server_info.rs, server_extras.rs, internal.rs, models.rs
extras/
  web/                 page scripts (one per tab or feature; msm-common.js is shared)
  nginx/, system/      nginx site, firewall, sandbox, Linux update helper
scripts/               bootstrap.sh, install.sh, install-extras.sh, uninstall.sh
release-notes/         one file per version, used as the GitHub release text
```

## Development

You need a current stable Rust toolchain and a C linker (`build-essential`).

```bash
cargo build --release
cargo test --release
```

To try the panel locally, run it from an empty folder: it stores its data in
the current folder.

```bash
mkdir -p /tmp/minepanel-dev && cd /tmp/minepanel-dev
MC_ADMIN_PASSWORD='choose-a-test-password' PORT=18099 MC_BIND=127.0.0.1 ~/src/minecraft-server-manager/target/release/mc-web-manager
```

Then open `http://127.0.0.1:18099/` and sign in as `admin`.

The API is what the pages use: sign in with `POST /login`
(`{"username","password","otp"}`), then send the session cookie or
`Authorization: Bearer <token>`. Requests that change something must come from
the panel's own origin. For example:

```bash
TOKEN=$(curl -s -H 'Content-Type: application/json' -H 'Origin: http://127.0.0.1:18099' -d '{"username":"admin","password":"choose-a-test-password"}' http://127.0.0.1:18099/login | python3 -c 'import sys,json; print(json.load(sys.stdin)["token"])')
curl -s -H "Authorization: Bearer $TOKEN" http://127.0.0.1:18099/servers
```

All routes are listed in `src/main.rs` (search for `.route(`).

**Contributing:** keep changes small and focused, run `cargo test --release`
before sending them, and describe user-visible changes in
`release-notes/v<version>.md`. Pushing a `v*` tag makes GitHub Actions build
the release and attach the program, the installer and their checksums.

## License

[PolyForm Noncommercial 1.0.0](LICENSE): free for personal, educational,
charitable and internal use; commercial use needs a paid licence from the
copyright holder. Not an OSI-approved open-source licence.
