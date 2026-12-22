<div align="center">

<img src="public/vohumanah-logo.png" width="220" alt="VohuManah" />

# نصب‌کننده سامانه وُهُومَنَهْ | VohuManah Installer

**English below** | **راهنمای فارسی در بالا**

</div>

---

## راهنمای فارسی (کاربران نهایی)

این نصب‌کننده با **Rust** و **Tauri v2** ساخته شده و اجرای سامانه کتابخانه دیجیتال **وُهُومَنَهْ** را روی **Windows 10/11**، **macOS (Intel و Apple Silicon)** و **Linux** ساده می‌کند.

### ۱. کدام فایل را اجرا کنم؟

| سیستم‌عامل / محیط | فایل اجرایی | نوع رابط |
|---|---|---|
| Windows 10 / 11 | `VohuManah Installer_*_x64-setup.exe` یا `.msi` | رابط گرافیکی فارسی (GUI) |
| macOS (Apple Silicon M1–M4) | `VohuManah Installer_*_aarch64.dmg` | رابط گرافیکی فارسی (GUI) |
| macOS (Intel) | `VohuManah Installer_*_x64.dmg` | رابط گرافیکی فارسی (GUI) |
| Linux (دسکتاپ) | `*.AppImage` / `*.deb` / `*.rpm` | رابط گرافیکی فارسی (GUI) |
| Linux VPS (سرور بدون محیط گرافیکی) | `vohumanah-installer-tui` | رابط ترمینال (TUI) + پشتیبانی `acme.sh` |

> **توجه مهم برای مک با پردازنده Apple Silicon (M1/M2/M3/M4):**  
> ایمیج SQL Server 2025 برای معماری `linux/amd64` ارائه می‌شود. در **Docker Desktop → Settings → General** گزینه **Use Rosetta for x86_64/amd64 emulation on Apple Silicon** را فعال کنید.

---

### ۲. راه‌اندازی سریع (حالت خودکار — توصیه‌شده)

1. برنامه نصب‌کننده را باز کنید.
2. در بخش **بررسی پیش‌نیازها** مطمئن شوید Docker و Docker Compose v2 نصب و فعال هستند (در صورت نبود، دکمه **نصب خودکار Docker** در دسترس است).
3. حالت **خودکار** را انتخاب کنید و مسیر پروژه (یا گزینه **Clone از GitHub**) را مشخص نمایید.
4. روی **شروع نصب و راه‌اندازی** کلیک کنید:
   - محیط اجرا به‌صورت پیش‌فرض روی `Production` تنظیم می‌شود.
   - رمز عبور **SQL Server** و کلیدهای **JWT** به‌صورت تصادفی و امن تولید شده و در `docker/.env` (با مجوز محدود `0600` یا ACL محدود ویندوز) ذخیره می‌شوند.
   - پورت‌های داخلی `sql-server` (`1433`)، `web-api` (`5000`) و `seq` (`8081`) به‌صورت امن روی `127.0.0.1` محدود می‌شوند و رابط وب روی پورت `5002` در شبکه در دسترس است.
   - فایل‌های آپلودی (`/app/wwwroot/uploads`) روی مسیر `/web-app/data` (در ویندوز `C:/web-app/data`) در سیستم میزبان نگهداری می‌شوند تا پس از آپدیت حذف نشوند.
   - ایمیج‌ها ابتدا از **GitHub Container Registry (GHCR)** دریافت می‌شوند و در صورت هرگونه خطا، به‌صورت خودکار روی سیستم شما از سورس ساخته می‌شوند.
5. پس از پایان نصب، آدرس دسترسی وب، رمز SQL Server و حساب اولیه مدیر (`admin` / `1234` با اجبار به تغییر رمز در اولین ورود) نمایش داده می‌شود و می‌توانید یک گزارش امن (`.txt`) ذخیره کنید.

---

### ۳. بخش‌های برنامه گرافیکی

- **نصب و راه‌اندازی**: حالت خودکار / پیشرفته (انتخاب IP، پورت، دامنه، نسخه SQL Server Express/Developer، پراکسی و رجیستری).
- **سلامت و مانیتورینگ**: پایش زنده وضعیت کانتینرها، `GET /health`، مصرف CPU/RAM/شبکه/دیسک، حجم‌ها، کنترل شروع/توقف/راه‌اندازی مجدد و مشاهده لاگ‌ها.
- **بکاپ و بازگردانی**: بکاپ دیتابیس (`.bak`) از طریق `dbo.usp_BackupDatabase` یا بکاپ کامل (دیتابیس + آپلودها + `.env`) با قابلیت رمزگذاری **AES-256-GCM** و بازگردانی کامل.
- **دامنه و SSL**: راهنمای گام‌به‌گام VPS، بررسی DNS و پورت‌های ۸۰/۴۴۳، صدور گواهی خودکار **Let's Encrypt** با Caddy، یا گواهی داخلی برای IP همراه با دریافت فایل `.crt` برای نصب روی کلاینت‌ها.
- **بروزرسانی و Rollback**: بررسی Release/Tag در GitHub (و در صورت نبود تگ، آخرین commit روی `master`)، بکاپ خودکار پیش از ارتقا، دریافت ایمیج از GHCR یا ساخت محلی، و امکان بازگشت به نسخه قبلی. **کلید `JWT_SECRET` در آپدیت تغییر نمی‌کند** تا احراز هویت دومرحله‌ای کاربران حفظ شود.
- **تنظیمات و `.env`**: مشاهده امن مقادیر فایل `docker/.env` (مخفی‌سازی رمزها و دکمه کپی).

---

### ۴. اجرا روی سرور لینوکس بدون رابط گرافیکی (VPS / TUI + `acme.sh`)

```bash
tar -xzf vohumanah-installer-linux-x64-tui.tar.gz
chmod +x vohumanah-installer-tui
./vohumanah-installer-tui /path/to/VohuManah.Core
```

- با کلیدهای `↑` / `↓` (یا `j` / `k`) جابه‌جا شوید و با `Enter` انتخاب کنید.
- گزینه **7) Domain & SSL via acme.sh** به‌صورت خودکار `acme.sh` را نصب کرده، گواهی **Let's Encrypt** صادر می‌کند، کلید خصوصی را با مجوز `0600` در `docker/certs/` قرار می‌دهد، Caddy را با HTTPS و `COOKIE_SECURE=1` فعال می‌کند و تمدید خودکار cron را تنظیم می‌نماید.

> **هشدار امنیتی:**  
> برای انتشار این برنامه روی یک دامنه، به یک سرور مجازی خصوصی (VPS) با آدرس IP عمومی ثابت و تنظیمات حرفه‌ای نیاز دارید. اگر چنین سروری ندارید، قبل از ادامه، آن را تهیه و آماده کنید.

---

### ۵. اجرای دستی با Docker Compose (مرجع)

همیشه از فایل `docker-compose.yml` به‌صورت صریح استفاده کنید تا فایل توسعه `docker-compose.override.yml` تنظیمات Production را بازنویسی نکند:

```bash
cd VohuManah.Core/docker
docker compose -f docker-compose.yml --env-file .env up -d
```

---

## English Guide (End Users)

The **VohuManah Installer** is built with **Rust** and **Tauri v2** to install, monitor, back up, secure, and update the VohuManah Digital Library across **Windows 10/11**, **macOS (Intel & Apple Silicon)**, and **Linux** (plus a zero-GUI-dependency **Linux TUI** for headless VPS servers).

### 1. Which binary should I run?

| Platform / Environment | Package | Interface |
|---|---|---|
| Windows 10 / 11 | `VohuManah Installer_*_x64-setup.exe` or `.msi` | Persian RTL Desktop GUI |
| macOS (Apple Silicon M1–M4) | `VohuManah Installer_*_aarch64.dmg` | Persian RTL Desktop GUI |
| macOS (Intel) | `VohuManah Installer_*_x64.dmg` | Persian RTL Desktop GUI |
| Linux Desktop | `*.AppImage` / `*.deb` / `*.rpm` | Persian RTL Desktop GUI |
| Headless Linux VPS | `vohumanah-installer-tui` | Terminal UI (TUI) + `acme.sh` SSL |

> **Apple Silicon (M1–M4) note:**  
> Microsoft publishes SQL Server 2025 container images for `linux/amd64` only. In **Docker Desktop → Settings → General**, enable **Use Rosetta for x86_64/amd64 emulation on Apple Silicon**.

### 2. Quick Start (Automatic Mode)

1. Launch the installer.
2. In **Prerequisites**, verify Docker Engine and Compose v2 are installed and running (an optional **Auto-install Docker** button is available where supported).
3. Select **Automatic** mode and choose your local `VohuManah.Core` directory (or **Clone from GitHub**).
4. Click **Start Install**:
   - Defaults to `ASPNETCORE_ENVIRONMENT=Production`, SQL Server **2025 Express** (50 GB free relational DB limit), and default ports (`5002` Web UI on `0.0.0.0`; `5000` API, `1433` SQL Server, and `8081` Seq bound safely to `127.0.0.1`).
   - Generates strong random **SQL Server password** and 512-bit **JWT secret** into `docker/.env` with restricted permissions (`0600` on Unix / user-only `icacls` on Windows).
   - Persists uploaded attachments/covers (`/app/wwwroot/uploads`) to `/web-app/data` on the host (`C:/web-app/data` on Windows). Seq runs in real-time without a persistent `/data` volume.
   - Pulls pre-built images from **GitHub Container Registry (GHCR)** first; if any failure occurs, automatically builds images from local project source.
5. After startup, view/copy your access URLs, SQL password, and initial admin login (`admin` / `1234`, password change forced on first sign-in), and optionally export a restricted `install-report.txt`.

### 3. Headless Linux VPS Mode (TUI + `acme.sh`)

```bash
tar -xzf vohumanah-installer-linux-x64-tui.tar.gz
chmod +x vohumanah-installer-tui
./vohumanah-installer-tui /path/to/VohuManah.Core
```

- Navigate with arrow keys (`↑`/`↓` or `j`/`k`), press `Enter` to select, `Esc`/`Q` to quit.
- Option **7) Domain & SSL via acme.sh** installs `acme.sh`, issues a Let's Encrypt certificate (standalone HTTP-01 or DNS plugin), writes `fullchain.pem`/`privkey.pem` to `docker/certs/` (`0600` perms), configures Caddy with `COOKIE_SECURE=1`, and sets up automatic cron renewal.

### 4. Key Features

- **Live Monitoring**: container health, `GET /health` check, CPU/RAM/Network/Disk usage (2s refresh), named volume sizes, uploads folder size, start/stop/restart controls, and service log viewer.
- **Backup & Restore**: invokes `dbo.usp_BackupDatabase` via `docker exec` (password passed via child environment, never on argv). Supports DB-only (`.bak`) or Full backups (DB + uploads + `.env`), optional **AES-256-GCM** passphrase encryption, and Restore.
- **HTTPS / Domain**: Caddy reverse proxy for automatic Let's Encrypt (domain), internal self-signed CA (LAN IP with `.crt` export for client trust), or `acme.sh` custom certificates. Includes verbatim VPS domain setup checklist with live DNS & port checks.
- **Updates & Rollback**: checks GitHub Releases / semver tags first and falls back to `master` commits. Takes a pre-update DB backup, preserves `JWT_SECRET` (required for existing 2FA devices), pulls from GHCR with local build fallback, and supports one-click rollback.
- **Security**: never modifies `docker-compose.override.yml` (always invokes `-f docker-compose.yml`), never runs `docker compose down -v`, never commits secrets, restricts `.env` and TLS key permissions.

### 5. Building From Source (Developers)

Requirements: **Node.js 20+**, **Rust (stable via rustup)**, and Tauri v2 OS prerequisites (WebView2 + MSVC on Windows; Xcode CLT on macOS; `libwebkit2gtk-4.1-dev` on Linux).

```bash
cd VohuManah.Core/installer
npm install
npx tauri build
cargo build --release --package vohumanah-installer-tui
```

GitHub Actions workflows in `.github/workflows/docker-images.yml` and `.github/workflows/installer-release.yml` automate GHCR image pushes and cross-platform installer builds.

---

Licensed under **GPL-3.0**. See `../COPYING`.
