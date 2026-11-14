# One-Line Install

## Option 1: From GitHub (recommended)

Host the repo on GitHub, then run on your server:

```bash
curl -fsSL https://raw.githubusercontent.com/YOUR_USERNAME/minecraft-manager/main/scripts/install.sh | sudo bash
```

## Option 2: From local zip file

```bash
# On your server, download the zip first, then:
cd /tmp && unzip 9.0.zip && cd minecraft-manager && sudo bash scripts/install.sh
```

## Option 3: Using bootstrap (downloads zip from URL)

```bash
MC_INSTALL_URL=https://your-host/9.0.zip curl -fsSL https://raw.githubusercontent.com/YOUR_USERNAME/minecraft-manager/main/scripts/bootstrap.sh | sudo bash
```

## Option 4: Fully offline (copy binary)

```bash
# Copy the binary to your server
scp target/release/mc-web-manager user@server:/tmp/
# On the server:
sudo mkdir -p /opt/mc-web-manager
sudo cp /tmp/mc-web-manager /opt/mc-web-manager/
sudo chmod +x /opt/mc-web-manager/mc-web-manager
# Then run install.sh (it will detect the local binary)
```

## What the one-line command does:

1. Downloads the install script
2. Updates system packages
3. Installs Java 8, 11, 17, 21
4. Creates service user and directories
5. Installs the binary
6. Creates systemd service
7. Configures firewall
8. Starts the service

## After install:

- Web UI: http://YOUR_SERVER_IP:8081
- Login: `admin` with a random password generated on first start:
  `sudo journalctl -u mc-web-manager | grep -A4 'INITIAL ADMIN'`
  (also saved to `/opt/mc-web-manager/initial_admin_password.txt`, mode 600 - delete it after use)
- Change the password after first login
