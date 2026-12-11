# Minepanel extras

Installed by `scripts/install-extras.sh` (and automatically at the end of
`scripts/install.sh`). Nothing here changes the panel program itself.

| Folder | What | Installed to |
|---|---|---|
| `nginx/` | HTTPS front end: security headers, login rate limit, page fixes, compression, loads the add-ons | `/etc/nginx/sites-available/mc-panel`, `/etc/nginx/conf.d/` |
| `web/` | Browser add-ons (reworked tabs, settings, 2FA login step…) | `/var/www/msm-ui/` |
| `system/` | Firewall rule for the panel's own port, service sandbox, country allow-list, automatic Linux updates | `/etc/mc-panel-firewall.nft`, `/etc/systemd/system/`, `/usr/local/sbin/` |

Scheduled modpack updates, 2FA, password rules and the extras for the Files,
Players, Config and Backup tabs are built into the panel (0.0.95 and newer).
Running the installer on a machine that still has the old Python helper
(`msm-updater`) moves its schedules, 2FA secrets and backup labels into the
panel and removes it.

Install or update:

```bash
sudo bash scripts/install-extras.sh
```

Remove (the panel stays installed):

```bash
sudo bash scripts/install-extras.sh --uninstall
```

The installer creates a private certificate authority for HTTPS. Download
`https://<server>/__msm/minepanel-ca.crt` and add it to your PC's trusted root
certificates to remove the browser warning.
