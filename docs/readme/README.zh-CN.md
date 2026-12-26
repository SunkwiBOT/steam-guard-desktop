<p align="center">
  <img src="../../ui/public/app-icon.svg" width="112" height="112" alt="Steam Guard Desktop 标志">
</p>

<h1 align="center">Steam Guard Desktop</h1>

<p align="center">
  <strong>您电脑上的 Steam Guard 验证器：为您的所有账户提供验证码、交易和市场确认。</strong><br>
  适用于 Linux、Windows 和 macOS 的桌面应用，同一应用也可以在 Docker 中运行，或显示在 Home Assistant 的侧边栏中。它可取代 Steam Desktop Authenticator，并能导入其文件。
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/steam-guard-desktop?label=release&color=66c0f4" alt="最新版本"></a>
  <a href="https://github.com/SunkwiBOT/steam-guard-desktop/releases"><img src="https://img.shields.io/github/downloads/SunkwiBOT/steam-guard-desktop/total?label=downloads&color=66c0f4" alt="下载量"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-66c0f4" alt="平台：Linux、Windows、macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/steam-guard-desktop"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-66c0f4?logo=docker&logoColor=white" alt="适用于 amd64 和 arm64 的 Docker 镜像"></a>
  <a href="https://github.com/SunkwiBOT/home-assistant-apps/tree/main/steam-guard"><img src="https://img.shields.io/badge/Home%20Assistant-app-66c0f4?logo=homeassistant&logoColor=white" alt="Home Assistant 应用"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-66c0f4" alt="MIT 许可证"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-steam-guard-desktop&label=views&color=66c0f4&style=flat" alt="浏览量">
</p>

<p align="center">
  <a href="https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps"><img src="https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg" alt="将此仓库添加到您的 Home Assistant"></a>
</p>

<p align="center">
  <a href="#download"><strong>下载</strong></a> •
  <a href="../wiki/README.md">文档</a> •
  <a href="https://github.com/SunkwiBOT/steam-account-switcher">Steam Account Switcher</a> •
  <a href="https://github.com/SunkwiBOT/steam-guard-desktop/issues/new">报告错误</a>
</p>

<p align="center"><sub>
  <a href="../../README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es-ES.md">Español&nbsp;(España)</a> ·
  <a href="README.es-419.md">Español&nbsp;(Latinoamérica)</a> ·
  <a href="README.pt-PT.md">Português&nbsp;(Portugal)</a> ·
  <a href="README.pt-BR.md">Português&nbsp;(Brasil)</a> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.nl.md">Nederlands</a> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.uk.md">Українська</a> ·
  <a href="README.cs.md">Čeština</a> ·
  <a href="README.hu.md">Magyar</a> ·
  <a href="README.ro.md">Română</a> ·
  <a href="README.bg.md">Български</a> ·
  <a href="README.el.md">Ελληνικά</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.sv.md">Svenska</a> ·
  <a href="README.da.md">Dansk</a> ·
  <a href="README.nb.md">Norsk&nbsp;bokmål</a> ·
  <a href="README.fi.md">Suomi</a> ·
  <strong>简体中文</strong> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.th.md">ไทย</a> ·
  <a href="README.vi.md">Tiếng&nbsp;Việt</a> ·
  <a href="README.id.md">Bahasa&nbsp;Indonesia</a>
</sub></p>

<p align="center">
  <a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="Steam Guard Desktop 视频介绍：实时验证码、复制验证码、文件夹、账户及其确认请求"></a>
</p>

## <a name="features"></a>功能

<table>
<tr><th>功能</th><th width="346">实际效果</th></tr>
<tr>
<td><strong>所有验证码集中在一页</strong><br>每个账户都有实时的 Steam Guard 验证码，在您的电脑上生成，并显示剩余时间和复制按钮。通过通知区域的菜单即可复制验证码，无需打开窗口。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/codes.avif"><img src="../media/en/codes.avif" width="320" alt="30 秒结束时所有卡片上的验证码更新，然后复制其中一个"></a></td>
</tr>
<tr>
<td><strong>交易与市场上架</strong><br>无需手机，即可接受或拒绝每个账户的待处理确认请求。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/confirmations.avif"><img src="../media/en/confirmations.avif" width="320" alt="账户的确认请求：接受一笔交易，拒绝一个市场上架"></a></td>
</tr>
<tr>
<td><strong>关联新的验证器</strong><br>使用密码登录，然后输入短信或电子邮件中的验证码。其他设备上的验证器可以转移到这里。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/add-account.avif"><img src="../media/en/add-account.avif" width="320" alt="关联新的验证器：登录、电子邮件验证码、短信验证码，然后是新账户的页面"></a></td>
</tr>
<tr>
<td><strong>从 Steam Desktop Authenticator 导入</strong><br>支持其 <code>.maFile</code> 文件，包括已加密的文件。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/import-mafile.avif"><img src="../media/en/import-mafile.avif" width="320" alt="选择并导入 .maFile，然后显示账户页面"></a></td>
</tr>
<tr>
<td><strong>加密的保险库</strong><br>所有机密数据都存放在一个本地保险库中，用您设置的密码加密，并在您选择的时间后重新锁定。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/vault.avif"><img src="../media/en/vault.avif" width="320" alt="添加保险库密码，锁定保险库，然后用密码解锁"></a></td>
</tr>
<tr>
<td><strong>可随身携带的备份</strong><br>您的所有验证器都保存在一个 <code>.steamguard</code> 文件中，可按需为其设置单独的密码，并可用于任何电脑。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/backup.avif"><img src="../media/en/backup.avif" width="320" alt="使用备份密码导出所有验证器，然后导入备份：新增一个账户"></a></td>
</tr>
<tr>
<td><strong>文件夹、颜色与搜索</strong><br>将账户归入带有专属图标的文件夹，为卡片设置颜色，并在所有文件夹中搜索。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/folders.avif"><img src="../media/en/folders.avif" width="320" alt="通过菜单将账户移入文件夹，打开该文件夹，然后跨文件夹搜索"></a></td>
</tr>
<tr>
<td><strong>各种 Steam ID</strong><br>SteamID 64、账户 ID、Steam2、Steam3、FiveM/HEX、个人资料链接和邀请链接，以及登录名和恢复代码，在您要求显示之前保持隐藏。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/account-ids.avif"><img src="../media/en/account-ids.avif" width="320" alt="显示并复制登录名，显示 Steam ID 并复制其中一个，然后显示恢复代码"></a></td>
</tr>
<tr>
<td><strong>按您的习惯设置</strong><br>29 种语言、开机时启动、通知区域图标、模糊显示验证码、隐藏名称和 Steam ID，已签名的更新在您同意后安装。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/settings.avif"><img src="../media/en/settings.avif" width="320" alt="语言列表、开启验证码模糊显示、日志，以及检查更新"></a></td>
</tr>
<tr>
<td><strong>在 Home Assistant 中</strong><br>在 Home Assistant 侧边栏中使用相同的验证码、确认请求和备份，手机上也可以。在那里必须设置保险库密码。在服务器上，备份始终受密码保护。</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="在 Home Assistant 侧边栏中解锁保险库，然后在手机上显示相同的验证码"></a></td>
</tr>
</table>

<sub>这些视频中的账户、验证码和 Steam ID 均为虚构。</sub>

## <a name="download"></a>下载

| Windows | macOS | Linux | 服务器 |
|---|---|---|---|
| [安装程序](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_windows_x64-setup.exe) · [便携版](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_windows_x64_portable.exe)<br><sub>x64</sub> | [磁盘映像](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_macos_universal.dmg)<br><sub>13 或更高版本，Intel 和 Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_linux_x64.rpm)<br><sub>x86-64</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/steam-guard)<br><sub>amd64 和 arm64</sub> |

Steam Guard Desktop 仅通过[本项目的发布页面](https://github.com/SunkwiBOT/steam-guard-desktop/releases)、其 Home Assistant 应用和 Docker 镜像 `ghcr.io/sunkwibot/steam-guard-desktop` 提供：[请确认您下载的文件是正版](../wiki/genuine-download.md)。

<details>
<summary><strong>macOS</strong>：首次启动</summary>

macOS 版本未经公证：首次运行时，请先打开应用，然后前往**系统设置 › 隐私与安全性**，点按**仍要打开**。终端命令、数据文件夹和更新：[安装](../wiki/install.md)。

</details>

<details>
<summary><strong>Windows</strong>：首次启动</summary>

下载文件没有 Windows 签名，因此 Windows 可能会显示**Windows 已保护你的电脑**。请先[确认您下载的文件是正版](../wiki/genuine-download.md)，然后依次点击**更多信息**和**仍要运行**。

</details>

<details>
<summary><a name="docker"></a><strong>Docker</strong>：<code>docker-compose.yml</code></summary>

```yaml
services:
  steam-guard:
    image: ghcr.io/sunkwibot/steam-guard-desktop:latest
    container_name: steam-guard
    restart: unless-stopped
    ports:
      - "127.0.0.1:8080:8080"
    environment:
      SGD_PASSWORD: "change-me"   # 必填：您自己的密码，至少 12 个字符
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

替换密码，运行 `docker compose up -d`，然后在该电脑上打开 <http://localhost:8080>，输入密码并设置保险库密码（在那里为必填）。所有变量，以及如何通过反向代理使用 HTTPS 从其他设备打开：[安装](../wiki/install.md#on-a-server)。

</details>

## 文档

| | |
|---|---|
| **入门** | [安装](../wiki/install.md) · [添加账户](../wiki/add-an-account.md) · [设置](../wiki/settings.md) |
| **日常使用** | [验证码与确认请求](../wiki/codes-and-confirmations.md) · [保险库与备份](../wiki/vault-and-backups.md) |
| **在服务器上运行** | [Docker](../wiki/install.md#on-a-server) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/steam-guard) |
| **帮助** | [常见问题](../wiki/faq.md) · [工作原理](../wiki/how-it-works.md) · [安全与隐私](../wiki/security-and-privacy.md) |
| **参与贡献** | [从源码构建](../wiki/build-from-source.md) |

<sub>详细文档为英文。</sub>

> [!WARNING]
> 请导出一份备份，**并且**记下每个恢复代码。如果两者都没有，就只有 Steam 客服能从您的账户中移除验证器。
>
> 在您玩游戏的电脑上使用验证器，保护效果不如单独的手机：那台电脑上的恶意软件可能同时窃取您的密码和验证码。

在同一个 Steam 客户端上使用多个账户？[**Steam Account Switcher**](https://github.com/SunkwiBOT/steam-account-switcher) 可一键切换账户，并能导入相同的 `.steamguard` 备份。

本项目与 Valve 无关联。Steam 和 Steam Guard 是 Valve Corporation 的商标。
