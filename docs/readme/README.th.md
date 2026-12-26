<p align="center">
  <img src="../../ui/public/app-icon.svg" width="112" height="112" alt="โลโก้ Steam Guard Desktop">
</p>

<h1 align="center">Steam Guard Desktop</h1>

<p align="center">
  <strong>ตัวยืนยันตัวตน Steam Guard บนคอมพิวเตอร์ของคุณ: รหัส การแลกเปลี่ยน และการยืนยันตลาด สำหรับทุกบัญชีของคุณ</strong><br>
  แอปเดสก์ท็อปสำหรับ Linux, Windows และ macOS หรือแอปเดียวกันบน Docker หรือในแถบด้านข้างของ Home Assistant ใช้แทน Steam Desktop Authenticator และนำเข้าไฟล์ของโปรแกรมนั้นได้
</p>

<p align="center">
  <a href="https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest"><img src="https://img.shields.io/github/v/release/SunkwiBOT/steam-guard-desktop?label=release&color=66c0f4" alt="รุ่นล่าสุด"></a>
  <a href="https://github.com/SunkwiBOT/steam-guard-desktop/releases"><img src="https://img.shields.io/github/downloads/SunkwiBOT/steam-guard-desktop/total?label=downloads&color=66c0f4" alt="ยอดดาวน์โหลด"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows%20%7C%20macOS-66c0f4" alt="แพลตฟอร์ม: Linux, Windows, macOS"></a>
  <a href="https://github.com/users/SunkwiBOT/packages/container/package/steam-guard-desktop"><img src="https://img.shields.io/badge/docker-amd64%20%7C%20arm64-66c0f4?logo=docker&logoColor=white" alt="อิมเมจ Docker สำหรับ amd64 และ arm64"></a>
  <a href="https://github.com/SunkwiBOT/home-assistant-apps/tree/main/steam-guard"><img src="https://img.shields.io/badge/Home%20Assistant-app-66c0f4?logo=homeassistant&logoColor=white" alt="แอป Home Assistant"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-66c0f4" alt="สัญญาอนุญาต MIT"></a>
  <img src="https://komarev.com/ghpvc/?username=SunkwiBOT-steam-guard-desktop&label=views&color=66c0f4&style=flat" alt="ยอดเข้าชม">
</p>

<p align="center">
  <a href="https://my.home-assistant.io/redirect/supervisor_add_addon_repository/?repository_url=https%3A%2F%2Fgithub.com%2FSunkwiBOT%2Fhome-assistant-apps"><img src="https://my.home-assistant.io/badges/supervisor_add_addon_repository.svg" alt="เพิ่มที่เก็บโค้ดนี้เข้า Home Assistant ของคุณ"></a>
</p>

<p align="center">
  <a href="#download"><strong>ดาวน์โหลด</strong></a> •
  <a href="../wiki/README.md">เอกสารประกอบ</a> •
  <a href="https://github.com/SunkwiBOT/steam-account-switcher">Steam Account Switcher</a> •
  <a href="https://github.com/SunkwiBOT/steam-guard-desktop/issues/new">รายงานบั๊ก</a>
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
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <strong>ไทย</strong> ·
  <a href="README.vi.md">Tiếng&nbsp;Việt</a> ·
  <a href="README.id.md">Bahasa&nbsp;Indonesia</a>
</sub></p>

<p align="center">
  <a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/presentation.avif"><img src="../media/en/presentation.avif" alt="วิดีโอแนะนำ Steam Guard Desktop: รหัสแบบสด การคัดลอกรหัส โฟลเดอร์ บัญชีและการยืนยันของบัญชี"></a>
</p>

## <a name="features"></a>ฟีเจอร์

<table>
<tr><th>ฟีเจอร์</th><th width="346">การใช้งานจริง</th></tr>
<tr>
<td><strong>ทุกรหัสในหน้าเดียว</strong><br>รหัส Steam Guard แบบสดสำหรับแต่ละบัญชี สร้างบนคอมพิวเตอร์ของคุณ พร้อมเวลาที่เหลือและปุ่มคัดลอก เมนูในพื้นที่แจ้งเตือนคัดลอกรหัสได้โดยไม่ต้องเปิดหน้าต่าง</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/codes.avif"><img src="../media/en/codes.avif" width="320" alt="รหัสบนทุกการ์ดเปลี่ยนเมื่อครบ 30 วินาที แล้วคัดลอกหนึ่งรหัส"></a></td>
</tr>
<tr>
<td><strong>การแลกเปลี่ยนและการลงขายในตลาด</strong><br>ยอมรับหรือปฏิเสธการยืนยันที่รอดำเนินการของแต่ละบัญชีโดยไม่ต้องใช้โทรศัพท์</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/confirmations.avif"><img src="../media/en/confirmations.avif" width="320" alt="การยืนยันของบัญชี: ยอมรับการแลกเปลี่ยนและปฏิเสธการลงขายในตลาด"></a></td>
</tr>
<tr>
<td><strong>เชื่อมโยงตัวยืนยันตัวตนใหม่</strong><br>ลงชื่อเข้าใช้ด้วยรหัสผ่าน แล้วพิมพ์รหัสที่ได้รับทาง SMS หรืออีเมล ตัวยืนยันตัวตนบนอุปกรณ์อื่นสามารถย้ายมาที่นี่ได้</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/add-account.avif"><img src="../media/en/add-account.avif" width="320" alt="การเชื่อมโยงตัวยืนยันตัวตนใหม่: การลงชื่อเข้าใช้ รหัสจากอีเมล รหัสจาก SMS แล้วหน้าของบัญชีใหม่"></a></td>
</tr>
<tr>
<td><strong>นำเข้าจาก Steam Desktop Authenticator</strong><br>รองรับไฟล์ <code>.maFile</code> รวมถึงไฟล์ที่เข้ารหัส</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/import-mafile.avif"><img src="../media/en/import-mafile.avif" width="320" alt="การเลือกและนำเข้า .maFile แล้วหน้าของบัญชี"></a></td>
</tr>
<tr>
<td><strong>ตู้นิรภัยที่เข้ารหัส</strong><br>ตู้นิรภัยในเครื่องเพียงตู้เดียวสำหรับข้อมูลลับทั้งหมด เข้ารหัสด้วยรหัสผ่านที่คุณตั้ง และล็อกอีกครั้งหลังเวลาที่คุณเลือก</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/vault.avif"><img src="../media/en/vault.avif" width="320" alt="การเพิ่มรหัสผ่านตู้นิรภัย การล็อกตู้นิรภัย แล้วปลดล็อกด้วยรหัสผ่าน"></a></td>
</tr>
<tr>
<td><strong>ข้อมูลสำรองที่พกไปได้ทุกที่</strong><br>ตัวยืนยันตัวตนทั้งหมดของคุณในไฟล์ <code>.steamguard</code> ไฟล์เดียว ซึ่งตั้งรหัสผ่านแยกต่างหากได้หากต้องการ ใช้ได้กับคอมพิวเตอร์ทุกเครื่อง</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/backup.avif"><img src="../media/en/backup.avif" width="320" alt="การส่งออกตัวยืนยันตัวตนทั้งหมดด้วยรหัสผ่านข้อมูลสำรอง แล้วนำเข้าข้อมูลสำรอง: เพิ่มหนึ่งบัญชี"></a></td>
</tr>
<tr>
<td><strong>โฟลเดอร์ สี และการค้นหา</strong><br>จัดบัญชีไว้ในโฟลเดอร์ที่มีไอคอนของตัวเอง ใส่สีให้การ์ด และค้นหาได้ในทุกโฟลเดอร์พร้อมกัน</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/folders.avif"><img src="../media/en/folders.avif" width="320" alt="การย้ายบัญชีไปยังโฟลเดอร์จากเมนู การเปิดโฟลเดอร์ แล้วค้นหาข้ามโฟลเดอร์"></a></td>
</tr>
<tr>
<td><strong>Steam ID ทุกรูปแบบ</strong><br>SteamID 64, ID บัญชี, Steam2, Steam3, FiveM/HEX, ลิงก์โปรไฟล์และลิงก์คำเชิญ พร้อมชื่อสำหรับลงชื่อเข้าใช้และรหัสกู้คืน ซึ่งซ่อนไว้จนกว่าคุณจะขอดู</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/account-ids.avif"><img src="../media/en/account-ids.avif" width="320" alt="การแสดงและคัดลอกชื่อสำหรับลงชื่อเข้าใช้ การแสดง Steam ID และคัดลอกหนึ่งรายการ แล้วแสดงรหัสกู้คืน"></a></td>
</tr>
<tr>
<td><strong>ตั้งค่าได้ตามใจคุณ</strong><br>29 ภาษา เริ่มพร้อมกับระบบ ไอคอนในพื้นที่แจ้งเตือน การเบลอรหัส การซ่อนชื่อและ Steam ID และอัปเดตที่มีลายเซ็นซึ่งติดตั้งเมื่อคุณสั่ง</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/settings.avif"><img src="../media/en/settings.avif" width="320" alt="รายการภาษา การเปิดใช้การเบลอรหัส บันทึกการทำงาน และการตรวจสอบอัปเดต"></a></td>
</tr>
<tr>
<td><strong>ใน Home Assistant</strong><br>รหัส การยืนยัน และข้อมูลสำรองแบบเดียวกันจากแถบด้านข้างของ Home Assistant รวมถึงบนโทรศัพท์ของคุณ โดยที่นั่นจำเป็นต้องมีรหัสผ่านตู้นิรภัย บนเซิร์ฟเวอร์ ข้อมูลสำรองจะได้รับการป้องกันด้วยรหัสผ่านเสมอ</td>
<td><a href="https://raw.githubusercontent.com/SunkwiBOT/steam-guard-desktop/refs/heads/main/docs/media/en/home-assistant.avif"><img src="../media/en/home-assistant.avif" width="320" alt="ปลดล็อกตู้นิรภัยในแถบด้านข้างของ Home Assistant แล้วดูรหัสเดียวกันบนโทรศัพท์"></a></td>
</tr>
</table>

<sub>บัญชี รหัส และ Steam ID ทั้งหมดในวิดีโอเหล่านี้เป็นข้อมูลสมมติ</sub>

## <a name="download"></a>ดาวน์โหลด

| Windows | macOS | Linux | เซิร์ฟเวอร์ |
|---|---|---|---|
| [ตัวติดตั้ง](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_windows_x64-setup.exe) · [แบบพกพา](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_windows_x64_portable.exe)<br><sub>x64</sub> | [ดิสก์อิมเมจ](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_macos_universal.dmg)<br><sub>13 ขึ้นไป, Intel และ Apple Silicon</sub> | [AppImage](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_linux_x64.AppImage) · [.deb](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_linux_x64.deb) · [.rpm](https://github.com/SunkwiBOT/steam-guard-desktop/releases/latest/download/steam-guard-desktop_linux_x64.rpm)<br><sub>x86-64</sub> | [Docker](#docker) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/steam-guard)<br><sub>amd64 และ arm64</sub> |

Steam Guard Desktop มาจาก[รีลีสของโปรเจกต์นี้](https://github.com/SunkwiBOT/steam-guard-desktop/releases) แอป Home Assistant และอิมเมจ Docker `ghcr.io/sunkwibot/steam-guard-desktop` เท่านั้น: [ตรวจสอบว่าไฟล์ที่คุณดาวน์โหลดเป็นของแท้](../wiki/genuine-download.md)

<details>
<summary><strong>macOS</strong>: การเปิดครั้งแรก</summary>

บิลด์ macOS ไม่ได้ผ่านการรับรองจาก Apple (notarization) ในครั้งแรก ให้เปิดแอป จากนั้นไปที่
**การตั้งค่าระบบ › ความเป็นส่วนตัวและความปลอดภัย** แล้วคลิก **ยืนยันจะเปิด** คำสั่งเทอร์มินัล
โฟลเดอร์ข้อมูล และการอัปเดต: [การติดตั้ง](../wiki/install.md)

</details>

<details>
<summary><strong>Windows</strong>: การเปิดครั้งแรก</summary>

ไฟล์ดาวน์โหลดไม่ได้ลงนามสำหรับ Windows จึงอาจมีข้อความแจ้งว่า Windows ได้ปกป้องพีซีของคุณแล้ว
ก่อนอื่นให้[ตรวจสอบว่าไฟล์ที่คุณดาวน์โหลดเป็นของแท้](../wiki/genuine-download.md) จากนั้นคลิก
**ข้อมูลเพิ่มเติม** แล้วคลิกปุ่มสำหรับเปิดแอปต่อไป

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
      SGD_PASSWORD: "change-me"   # จำเป็น: รหัสผ่านของคุณเอง ยาว 12 ตัวอักษรขึ้นไป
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

เปลี่ยนรหัสผ่าน รัน `docker compose up -d` แล้วเปิด <http://localhost:8080> บนเครื่องนั้น ใส่รหัสผ่าน แล้วตั้งรหัสผ่านตู้นิรภัยซึ่งจำเป็นต้องมีที่นั่น ตัวแปรทั้งหมด และ HTTPS หลัง reverse proxy เพื่อเปิดจากอุปกรณ์อื่น: [การติดตั้ง](../wiki/install.md#on-a-server)

</details>

## เอกสารประกอบ

| | |
|---|---|
| **เริ่มต้นใช้งาน** | [การติดตั้ง](../wiki/install.md) · [เพิ่มบัญชี](../wiki/add-an-account.md) · [การตั้งค่า](../wiki/settings.md) |
| **ใช้งานทุกวัน** | [รหัสและการยืนยัน](../wiki/codes-and-confirmations.md) · [ตู้นิรภัยและข้อมูลสำรอง](../wiki/vault-and-backups.md) |
| **รันบนเซิร์ฟเวอร์** | [Docker](../wiki/install.md#on-a-server) · [Home Assistant](https://github.com/SunkwiBOT/home-assistant-apps/tree/main/steam-guard) |
| **ความช่วยเหลือ** | [คำถามที่พบบ่อย](../wiki/faq.md) · [วิธีการทำงาน](../wiki/how-it-works.md) · [ความปลอดภัยและความเป็นส่วนตัว](../wiki/security-and-privacy.md) |
| **ร่วมพัฒนา** | [บิลด์จากซอร์สโค้ด](../wiki/build-from-source.md) |

<sub>เอกสารประกอบฉบับละเอียดเป็นภาษาอังกฤษ</sub>

> [!WARNING]
> ส่งออกข้อมูลสำรอง **และ** จดรหัสกู้คืนทุกรหัส หากไม่มีทั้งสองอย่าง มีเพียงฝ่ายสนับสนุนของ Steam
> เท่านั้นที่นำตัวยืนยันตัวตนออกจากบัญชีของคุณได้
>
> ตัวยืนยันตัวตนบนคอมพิวเตอร์ที่คุณใช้เล่นเกมปกป้องคุณได้น้อยกว่าโทรศัพท์แยกต่างหาก เพราะมัลแวร์ในเครื่องนั้นขโมยได้ทั้งรหัสผ่านและรหัสของคุณ

ใช้หลายบัญชีในไคลเอนต์ Steam เดียวใช่ไหม
[**Steam Account Switcher**](https://github.com/SunkwiBOT/steam-account-switcher)
สลับระหว่างบัญชีได้ในคลิกเดียว และนำเข้าข้อมูลสำรอง `.steamguard` เดียวกันได้

โปรเจกต์นี้ไม่มีส่วนเกี่ยวข้องกับ Valve โดย Steam และ Steam Guard เป็นเครื่องหมายการค้าของ Valve
Corporation
