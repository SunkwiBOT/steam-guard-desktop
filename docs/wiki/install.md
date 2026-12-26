# Install

Download and install Steam Guard Desktop on Windows, macOS, Linux or a server, update it, and find where it keeps its data.

## Download

Download the file for your system from the
[latest release](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest).

| System | Package |
|---|---|
| **Windows** · x64 | [Installer](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_windows_x64-setup.exe) or [portable executable](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_windows_x64_portable.exe) |
| **macOS** 13 or later · Intel and Apple Silicon | [Disk image](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_macos_universal.dmg) (`.dmg`) |
| **Linux** · x86-64 | [`.AppImage`](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_linux_x64.AppImage), [`.deb`](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_linux_x64.deb) (Debian, Ubuntu) or [`.rpm`](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_linux_x64.rpm) (Fedora, openSUSE) |

On Linux, you can also install from a terminal.

Debian, Ubuntu:

```bash
curl -LO https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_linux_x64.deb
sudo apt install ./steam-guard-desktop_linux_x64.deb
```

Fedora, openSUSE:

```bash
curl -LO https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_linux_x64.rpm
sudo dnf install ./steam-guard-desktop_linux_x64.rpm
# openSUSE: sudo zypper install ./steam-guard-desktop_linux_x64.rpm
```

AppImage, on any distribution:

```bash
curl -LO https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_linux_x64.AppImage
chmod +x steam-guard-desktop_linux_x64.AppImage
./steam-guard-desktop_linux_x64.AppImage
```

The same commands update an existing install: the file names do not change.

On Windows, a new version may show **Windows protected your PC**, because the app has no paid publisher
certificate. Click **More info**, then **Run anyway**.

The macOS build is not notarized. The first time, open the app: macOS blocks it. Then go to
**System Settings › Privacy & Security** and click **Open Anyway**.

In doubt about a file? [Check that it is genuine](genuine-download.md) first.

## On a server

The same app also runs on a server and opens in a browser, on your phone too.

**Home Assistant**: install the
[Steam Guard app](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/steam-guard). It opens
from the sidebar.

  <img src="../media/en/home-assistant.avif" alt="The vault unlocked in Home Assistant's sidebar, then the same codes on a phone">

**Docker**: download [`docker-compose.yml`](../../docker-compose.yml), replace the example password,
start it, then open `http://localhost:8080` on that machine:

```bash
docker compose up -d
```

To keep the data in a folder of your own instead of the volume, first give it to the user the server
runs as (`sudo chown 65532:65532 <folder>`), or write `user:` with the owner of the folder in the
compose file. Otherwise the server stops with `PermissionDenied`.

Never choose the folder of another running copy, the desktop app included: each would erase what the other
saves. The second one refuses to start, except where the first cannot be seen: with Docker Desktop, or on
a network share.

| Variable | What it does |
|---|---|
| `SGD_PASSWORD` | Opens the page: 12 characters or more. `SGD_PASSWORD_FILE` reads it from a file instead. |
| `SGD_ALLOWED_HOSTS` | The domain names you open the page at, separated by commas, without `https://`, port or path. IP addresses and local names (`.local`, `.home.arpa`, `.internal`) need nothing. |
| `TZ` | The time zone of the log, such as `Europe/Paris`. |

The vault password is required on a server, 12 characters or more too, and asked again each time it
restarts.

### Open it from another device

The page is plain HTTP. The compose file publishes it on the machine itself only, for a reverse proxy
that adds HTTPS. That proxy must:

- keep the `Host` header of the browser, and list that name in `SGD_ALLOWED_HOSTS`;
- send `X-Forwarded-Proto: https`, so the browser never sends the session over plain HTTP;
- let WebSockets through.

To open it from your network without a proxy, write `"8080:8080"` under `ports`. Both passwords, your
codes and the session then cross your network unencrypted. Never do that from the internet.

## Update

The app checks for a new version on its own, as often as you choose in **Settings › Preferences**. It downloads and
installs one only when you ask, and lists what changed in every version since yours, newest first.
Updates are signed, and the portable executable updates itself in place like the installer.

Updated by mistake on macOS 12 or older? Install
[1.1.0](https://github.com/SunkwiBOT/steam-guard-desktop/releases/tag/v1.1.0) again.

On a server, update the app from its page in Home Assistant, or run
`docker compose pull && docker compose up -d`.

## Your data

Everything is in one configuration folder:

- Linux: `~/.config/steam-guard-desktop`
- Windows: `%APPDATA%\steam-guard-desktop`
- macOS: `~/Library/Application Support/steam-guard-desktop`
- Docker: the `steam-guard-data` volume

One SQLite database holds the vault, the accounts, the folders and the settings; the log is next to it.
To move to another computer, or before reinstalling, export a
[`.steamguard` backup](vault-and-backups.md#backups).

## Uninstall

Uninstalling keeps your data, so that installing again finds it. Before deleting it, export a
backup or remove the authenticators from Steam:
afterwards only a recovery code, or Steam Support, can free an account.

- **Windows**: uninstall from **Settings › Apps**. Tick the box that deletes the application data to
  delete everything: the folder above, with the database and the logs, and the browser data in
  `%LOCALAPPDATA%\io.github.sunkwibot.steamguard`. An update never deletes anything. The portable
  executable has no uninstaller: delete the file, then those two folders.
- **macOS**: move the app to the Trash. The folder above stays: delete it by hand.
- **Linux**: remove the package, or delete the `.AppImage`. The folder above stays: delete it by hand.

On macOS and Linux, and for the portable executable, turn off **Start with my computer** first.
