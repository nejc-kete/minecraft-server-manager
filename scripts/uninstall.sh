#!/bin/bash
set -euo pipefail

if [ "$EUID" -ne 0 ]; then
    echo "Please run as root: sudo bash uninstall.sh"
    exit 1
fi

APP_DIR="/opt/mc-web-manager"
APP_USER="mcmanager"

echo "=== Uninstalling Minecraft Server Manager ==="

# Stop and disable service
rm -f /etc/sudoers.d/mc-web-manager
systemctl stop mc-web-manager 2>/dev/null || true
systemctl disable mc-web-manager 2>/dev/null || true
rm -f /etc/systemd/system/mc-web-manager.service
systemctl daemon-reload

# Remove firewall rules
if command -v ufw &>/dev/null; then
    ufw delete allow 8081/tcp 2>/dev/null || true
fi

# Remove logrotate config
rm -f /etc/logrotate.d/mc-web-manager

# Ask about data
read -p "Remove server data directory ($APP_DIR)? [y/N] " -n 1 -r
echo
if [[ $REPLY =~ ^[Yy]$ ]]; then
    rm -rf "$APP_DIR"
    echo "Data removed."
else
    echo "Data preserved at $APP_DIR"
fi

# Remove user
if id "$APP_USER" &>/dev/null; then
    userdel -r "$APP_USER" 2>/dev/null || userdel "$APP_USER" 2>/dev/null || true
fi

echo "Uninstall complete."
