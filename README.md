# Camel Linux XBPS Repo

Custom XBPS packages for Camel Linux.

## Packages
- `linux-cml` - Camel Linux kernel package (currently based on Void `linux6.18` 6.18.67_1, renamed/packaged as `linux-cml`)
- `fastfetch` - fastfetch with Camel branding/logo defaults

## Use on Camel / Void (XBPS)

```sh
sudo mkdir -p /etc/xbps.d
sudo tee /etc/xbps.d/10-camel-repo.conf >/dev/null <<'CONF'
repository=https://raw.githubusercontent.com/r3alw1nt3r/camel-repo/main
CONF

sudo xbps-install -S
sudo xbps-install linux-cml fastfetch
```

## Notes
- Repo is unsigned (simple `xbps-rindex` repodata).
- `linux-cml` provides the kernel image + modules used by Camel Linux.
