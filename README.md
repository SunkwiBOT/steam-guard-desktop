<p align="center">
  <img src="ui/public/app-icon.svg" width="112" height="112" alt="Steam Guard Desktop logo">
</p>

<h1 align="center">Steam Guard Desktop</h1>

<p align="center">
  <strong>The Steam Guard authenticator on your computer: codes, trades and market confirmations, for all your accounts.</strong><br>
  A desktop app for Linux, Windows and macOS, or the same app on Docker or in Home Assistant's sidebar. It replaces Steam Desktop Authenticator and imports its files.
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/steam-guard-desktop?label=release&color=66c0f4" alt="Latest release"></a>
  <a href="https://github.com/SunkwiBOT/steam-guard-desktop/releases"><img src="https://img.shields.io/github/downloads/SunkwiBOT/steam-guard-desktop/total?label=downloads&color=66c0f4" alt="Downloads"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-66c0f4" alt="Platforms: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/steam-guard-desktop"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-66c0f4?logo=docker&logoColor=white" alt="Docker image for amd64 and arm64"></a>
  <a href="https://github.com/SunkwiBOT/home-assistant-apps/tree/main/steam-guard"><img src="https://img.shields.io/badge/Home%20Assistant-app-66c0f4?logo=homeassistant&logoColor=white" alt="Home Assistant app"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-66c0f4" alt="MIT license"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-steam-guard-desktop&label=views&color=66c0f4&style=flat" alt="Views">
</p>

<p align="center">
  <a href="https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps"><img src="https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg" alt="Add the repository to your Home Assistant instance"></a>
</p>

<p align="center">
  <a href="#download"><strong>Download</strong></a> •
  <a href="docs/wiki/README.md">Documentation</a> •
  <a href="https://github.com/SunkwiBOT/steam-account-switcher">Steam Account Switcher</a> •
  <a href="https://github.com/SunkwiBOT/steam-guard-desktop/issues/new">Report a bug</a>
</p>

<p align="center"><sub>
  <strong>English</strong> ·
  <a href="docs/readme/README.fr.md">Français</a> ·
  <a href="docs/readme/README.de.md">Deutsch</a> ·
  <a href="docs/readme/README.es-ES.md">Español&nbsp;(España)</a> ·
  <a href="docs/readme/README.es-419.md">Español&nbsp;(Latinoamérica)</a> ·
  <a href="docs/readme/README.pt-PT.md">Português&nbsp;(Portugal)</a> ·
  <a href="docs/readme/README.pt-BR.md">Português&nbsp;(Brasil)</a> ·
  <a href="docs/readme/README.it.md">Italiano</a> ·
  <a href="docs/readme/README.nl.md">Nederlands</a> ·
  <a href="docs/readme/README.pl.md">Polski</a> ·
  <a href="docs/readme/README.ru.md">Русский</a> ·
  <a href="docs/readme/README.uk.md">Українська</a> ·
  <a href="docs/readme/README.cs.md">Čeština</a> ·
  <a href="docs/readme/README.hu.md">Magyar</a> ·
  <a href="docs/readme/README.ro.md">Română</a> ·
  <a href="docs/readme/README.bg.md">Български</a> ·
  <a href="docs/readme/README.el.md">Ελληνικά</a> ·
  <a href="docs/readme/README.tr.md">Türkçe</a> ·
  <a href="docs/readme/README.sv.md">Svenska</a> ·
  <a href="docs/readme/README.da.md">Dansk</a> ·
  <a href="docs/readme/README.nb.md">Norsk&nbsp;bokmål</a> ·
  <a href="docs/readme/README.fi.md">Suomi</a> ·
  <a href="docs/readme/README.zh-CN.md">简体中文</a> ·
  <a href="docs/readme/README.zh-TW.md">繁體中文</a> ·
  <a href="docs/readme/README.ja.md">日本語</a> ·
  <a href="docs/readme/README.ko.md">한국어</a> ·
  <a href="docs/readme/README.th.md">ไทย</a> ·
  <a href="docs/readme/README.vi.md">Tiếng&nbsp;Việt</a> ·
  <a href="docs/readme/README.id.md">Bahasa&nbsp;Indonesia</a>
</sub></p>

<p align="center">
  <a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/presentation.avif"><img src="docs/media/en/presentation.avif" alt="Video overview of Steam Guard Desktop: live codes, a copied code, a folder, an account and its confirmations"></a>
</p>

## <a name="features"></a>Features

<table>
<tr><th>Feature</th><th width="346">In action</th></tr>
<tr>
<td><strong>Every code on one page</strong><br>A live Steam Guard code for each account, made on your computer, with the time left and a copy button. The tray menu copies one without opening the window.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/codes.avif"><img src="docs/media/en/codes.avif" width="320" alt="The codes of every card change at the end of the 30 seconds, then one is copied"></a></td>
</tr>
<tr>
<td><strong>Trades and market listings</strong><br>Accept or refuse the pending confirmations of each account, without your phone.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/confirmations.avif"><img src="docs/media/en/confirmations.avif" width="320" alt="An account's confirmations: a trade accepted, a market listing refused"></a></td>
</tr>
<tr>
<td><strong>Link a new authenticator</strong><br>Sign in with the password, then type the SMS or e-mail code. An authenticator on another device can be transferred here.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/add-account.avif"><img src="docs/media/en/add-account.avif" width="320" alt="Linking a new authenticator: sign-in, the e-mail code, the SMS code, then the new account's page"></a></td>
</tr>
<tr>
<td><strong>Import from Steam Desktop Authenticator</strong><br>Its <code>.maFile</code> files, encrypted ones included.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/import-mafile.avif"><img src="docs/media/en/import-mafile.avif" width="320" alt="A .maFile chosen and imported, then the account's page"></a></td>
</tr>
<tr>
<td><strong>An encrypted vault</strong><br>One local vault for every secret, encrypted by the password you set, locked again after the delay you choose.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/vault.avif"><img src="docs/media/en/vault.avif" width="320" alt="A vault password added, the vault locked, then unlocked with the password"></a></td>
</tr>
<tr>
<td><strong>Backups that travel</strong><br>All your authenticators in one <code>.steamguard</code> file, with its own password if you want one, for any computer.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/backup.avif"><img src="docs/media/en/backup.avif" width="320" alt="Every authenticator exported with a backup password, then a backup imported: one account added"></a></td>
</tr>
<tr>
<td><strong>Folders, colours and search</strong><br>File accounts in folders with their own icon, colour a card, and search across all of them.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/folders.avif"><img src="docs/media/en/folders.avif" width="320" alt="An account moved to a folder from its menu, the folder opened, then a search across folders"></a></td>
</tr>
<tr>
<td><strong>Every Steam ID</strong><br>SteamID 64, account ID, Steam2, Steam3, FiveM/HEX, profile and invite links, plus the sign-in name and the recovery code, hidden until you ask.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/account-ids.avif"><img src="docs/media/en/account-ids.avif" width="320" alt="The sign-in name revealed and copied, the Steam IDs revealed, one copied, then the recovery code"></a></td>
</tr>
<tr>
<td><strong>Yours to set up</strong><br>29 languages, start with the system, tray icon, blurred codes, hidden names and Steam IDs, signed updates installed when you say so.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/settings.avif"><img src="docs/media/en/settings.avif" width="320" alt="The language list, blurred codes switched on, the log, an update check"></a></td>
</tr>
<tr>
<td><strong>In Home Assistant</strong><br>The same codes, confirmations and backups from Home Assistant's sidebar, on your phone too. The vault password is mandatory there. On a server, a backup is always protected by a password.</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/home-assistant.avif"><img src="docs/media/en/home-assistant.avif" width="320" alt="The vault unlocked in Home Assistant's sidebar, then the same codes on a phone"></a></td>
</tr>
</table>

<sub>Every account, code and Steam ID in these clips is made up.</sub>

## <a name="download"></a>Download

| Windows | macOS | Linux | Server |
|---|---|---|---|
| [Installer](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_windows_x64-setup.exe) · [portable](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_windows_x64_portable.exe)<br><sub>x64</sub> | [Disk image](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_macos_universal.dmg)<br><sub>13 or later, Intel and Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_linux_x64.rpm)<br><sub>x86-64</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/steam-guard)<br><sub>amd64 and arm64</sub> |

Steam Guard Desktop only comes from [this project's releases](https://github.com/SunkwiBOT/steam-guard-desktop/releases), its Home Assistant app and its Docker image `ghcr.io/sunkwibot/steam-guard-desktop`: [check that your download is genuine](docs/wiki/genuine-download.md).

<details>
<summary><strong>macOS</strong>: the first launch</summary>

The macOS build is not notarized: the first time, open the app, then go to
**System Settings › Privacy & Security** and click **Open Anyway**. Terminal commands, data
folders and updates: [Install](docs/wiki/install.md).

</details>

<details>
<summary><strong>Windows</strong>: the first launch</summary>

The downloads are not signed for Windows, which may show **Windows protected your PC**. First
[check that your download is genuine](docs/wiki/genuine-download.md), then click **More info** and
**Run anyway**.

</details>

<details>
<summary><a name="docker"></a><strong>Docker</strong>: <code>docker-compose.yml</code></summary>

```yaml
services:
  steam-guard:
    image: ghcr.io/sunkwibot/steam-guard-desktop:latest
    container_name: steam-guard
    restart: unless-stopped
    ports:
      - "127.0.0.1:8080:8080"
    environment:
      SGD_PASSWORD: "change-me"   # required: your own, 12 characters or more
      TZ: "Etc/UTC"
    volumes:
      - steam-guard-data:/data
    read_only: true
    cap_drop:
      - ALL
    security_opt:
      - no-new-privileges:true

volumes:
  steam-guard-data:
```

Replace the password, run `docker compose up -d`, then open <http://localhost:8080> on that machine, enter the password and choose the one of the vault, mandatory there. Every variable, and HTTPS behind a reverse proxy to open it from another device: [Install](docs/wiki/install.md#on-a-server).

</details>

## Documentation

| | |
|---|---|
| **Get started** | [Install](docs/wiki/install.md) · [Add an account](docs/wiki/add-an-account.md) · [Settings](docs/wiki/settings.md) |
| **Every day** | [Codes & confirmations](docs/wiki/codes-and-confirmations.md) · <a name="backups"></a>[Vault & backups](docs/wiki/vault-and-backups.md) |
| **Run on a server** | [Docker](docs/wiki/install.md#on-a-server) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/steam-guard) |
| **Help** | <a name="faq"></a>[FAQ](docs/wiki/faq.md) · <a name="how-it-works"></a>[How it works](docs/wiki/how-it-works.md) · <a name="security"></a>[Security & privacy](docs/wiki/security-and-privacy.md) |
| **Contribute** | <a name="build"></a>[Build from source](docs/wiki/build-from-source.md) |

> [!WARNING]
> Export a backup **and** write down each recovery code. Without both, only Steam Support can
> remove the authenticator from your account.
>
> An authenticator on the computer you play on protects you less than a separate phone: malware there can take both your password and your codes.

<a name="related-project"></a>Several accounts on one Steam client?
[**Steam Account Switcher**](https://github.com/SunkwiBOT/steam-account-switcher) switches between
them in one click, and imports the same `.steamguard` backups.

This project is not affiliated with Valve. Steam and Steam Guard are trademarks of Valve Corporation.
