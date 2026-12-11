# Installing Minepanel

The full guide is in [README.md](README.md#install-debian--ubuntu). In short:

## From a release (recommended)

1. Download `minepanel-installer-<version>.zip` from the
   [latest release](https://github.com/nejc-kete/minecraft-server-manager/releases/latest).
2. On the server:

```bash
unzip minepanel-installer-0.1.0.zip -d minepanel && cd minepanel
sudo bash scripts/install.sh
```

## Download and install in one go

`scripts/bootstrap.sh` downloads the installer zip and runs it. Give it the
address of the zip from the release page:

```bash
MC_INSTALL_URL=https://github.com/nejc-kete/minecraft-server-manager/releases/download/v0.1.0/minepanel-installer-0.1.0.zip \
  bash -c "$(curl -fsSL https://raw.githubusercontent.com/nejc-kete/minecraft-server-manager/main/scripts/bootstrap.sh)"
```

Run it as root (or put `sudo -E` in front, so `MC_INSTALL_URL` is kept).

## After install

- Open `https://<server>/` (or `http://<server>:8081` with `MSM_SKIP_EXTRAS=1`).
- Sign in as `admin`; the first password is in
  `/opt/mc-web-manager/initial_admin_password.txt`:

```bash
sudo cat /opt/mc-web-manager/initial_admin_password.txt
```

- Change it in Profile, turn on two-factor login there, then delete that file.
