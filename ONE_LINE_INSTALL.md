# Installing Minepanel

On a Debian or Ubuntu server:

```bash
curl -fsSL https://raw.githubusercontent.com/nejc-kete/minecraft-server-manager/main/scripts/bootstrap.sh | sudo bash
```

This downloads the newest release's installer (`minepanel-installer.zip`),
checks it against the SHA-256 published with it, and runs `scripts/install.sh`.
Nothing is installed if the checksum doesn't match.

Options go between `sudo` and `bash`:

```bash
curl -fsSL https://raw.githubusercontent.com/nejc-kete/minecraft-server-manager/main/scripts/bootstrap.sh | sudo MSM_ALLOW_COUNTRIES="SI" MSM_AUTO_UPDATES=1 bash
```

| Option | Effect |
|---|---|
| `MSM_ALLOW_COUNTRIES="SI"` | Web panel only from these countries (plus local networks) |
| `MSM_AUTO_UPDATES=1` | Automatic Linux security updates on |
| `MSM_SKIP_EXTRAS=1` | Panel only: plain HTTP on port 8081, no nginx |
| `MC_INSTALL_URL=…` and `MC_INSTALL_SHA256=…` | Install a specific installer zip instead of the newest |

## By hand

Download `minepanel-installer-<version>.zip` from the
[latest release](https://github.com/nejc-kete/minecraft-server-manager/releases/latest), then:

```bash
unzip minepanel-installer-0.1.1.zip -d minepanel && cd minepanel
sudo bash scripts/install.sh
```

## After install

- Open `https://<server>/` (or `http://<server>:8081` with `MSM_SKIP_EXTRAS=1`).
- Sign in as `admin`; the first password is in
  `/opt/mc-web-manager/initial_admin_password.txt`:

```bash
sudo cat /opt/mc-web-manager/initial_admin_password.txt
```

- Change it in Profile, turn on two-factor login there, then delete that file.

More in [README.md](README.md).
