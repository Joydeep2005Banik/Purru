# Security Policy

## Supported Versions

| Version | Supported |
| :--- | :--- |
| `v0.1.0` (0.1.x) | Yes |

## Verifying Official Releases

All official Purru binaries (`Purru-x86_64.AppImage`, `purru-x86_64.rpm`, `purru-0.1.0-1.x86_64.rpm`, and `purru-linux-x86_64.tar.gz`) are built in CI and published on [GitHub Releases](https://github.com/Joydeep2005Banik/Purru/releases) alongside a `SHA256SUMS.txt` checksum file.

To verify a downloaded artifact before installing or running:
```bash
sha256sum -c SHA256SUMS.txt --ignore-missing
```

## Reporting a Vulnerability

If you discover a security issue in Purru (for example, in the D-Bus tray interface, asset loader, or installer script):
1. **Do not open a public GitHub issue** with exploit details.
2. Report it privately using **GitHub Security Advisories** (`https://github.com/Joydeep2005Banik/Purru/security/advisories/new`) or reach out to the maintainer via [@Joydeep2005Banik](https://github.com/Joydeep2005Banik).
3. Please include Purru's version (`purru --version`), your OS/desktop environment, and reproduction steps. Reports will be acknowledged and reviewed promptly.

