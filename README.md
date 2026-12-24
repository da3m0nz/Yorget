<p align="center"><img src="assets/yorget-256.png" width="96" alt="Yorget"></p>

<h1 align="center">Yorget</h1>

<div dir="rtl">

**نصب خودکار برنامه‌ها بعد از نصب ویندوز.**
برنامه‌ها را یک بار انتخاب کنید؛ بعد از هر نصب ویندوز فقط Yorget را اجرا کنید و دکمه «نصب» را بزنید.

![Yorget](docs/screenshots/light.png)

<details>
<summary>تصاویر بیشتر</summary>

![در حال نصب](docs/screenshots/installing-light.png)
![افزودن برنامه](docs/screenshots/add-app-light.png)
![حالت تاریک](docs/screenshots/dark.png)
![در حال نصب، حالت تاریک](docs/screenshots/installing-dark.png)
![افزودن برنامه، حالت تاریک](docs/screenshots/add-app-dark.png)

</details>

## دانلود

آخرین نسخه را از بخش [Releases](../../releases) بگیرید (یا از بخش Actions → آخرین Build → Artifacts).
فایل zip را باز کنید و کل پوشه `Yorget` را روی فلش یا یک درایو دائمی بگذارید.

## امکانات

- نصب بی‌صدا از **winget** (مخزن رسمی مایکروسافت) — بدون کلیک
- نصب از **فایل نصبی** داخل پوشه `Installers` (برای برنامه‌هایی مثل NetMod که در winget نیستند)
- نصب از **لینک دانلود مستقیم** و اجرای **دستور** (مثل فعال‌سازی ‎.NET 3.5)
- **درایور کارت گرافیک**: تشخیص خودکار NVIDIA / AMD / Intel
- پکیج کامل **Visual C++ 2005 تا 2022**، DirectX و ‎.NET Desktop Runtime
- **کیبورد فارسی Persian Layout** داخل خود برنامه، با نیم‌فاصله روی Shift+Space
- لیست آماده با ۷۳ برنامه پرطرفدار در ۱۲ دسته (مرورگر، دانلود، پیام‌رسان، آفیس، چندرسانه‌ای، عکس، ابزار، امنیت، بازی، برنامه‌نویسی و …)؛ فقط موارد ضروری از اول تیک دارند
- لیست شما در `yorget.json` کنار برنامه ذخیره می‌شود؛ یک بار تنظیم، برای همیشه
- برنامه‌هایی که از قبل نصب‌اند رد می‌شوند؛ اجرای دوباره بی‌خطر است
- یک فایل exe مستقل، بدون نیاز به نصب پیش‌نیاز؛ روی ویندوز ۱۰ و ۱۱ تازه‌نصب اجرا می‌شود
- حالت روشن و تاریک (همراه با تنظیم ویندوز)، جستجو در لیست، جستجوی winget داخل برنامه

## ساختار پوشه

```
Yorget/
├── Yorget.exe
├── yorget.json          ← لیست شما (خودکار ساخته می‌شود)
└── Installers/
    ├── NetMod.exe       ← فایل‌های نصبی خودتان
    └── Drivers/         ← درایور گرافیک (اسم فایل شامل nvidia / amd / intel)
```

راهنمای کامل: [docs/راهنما.txt](docs/راهنما.txt)

</div>

## Build

Yorget is written in **Rust** with [iced](https://iced.rs) (one self-contained `Yorget.exe`, no runtime to install).

```bash
cargo build --release      # target/release/yorget.exe
cargo test
```

- Windows-only parts (winget, registry, GPU detection) are behind `cfg(windows)`, so the UI also builds and runs on Linux for development.
- `build.rs` embeds the icon, a manifest that asks for administrator rights, and the Persian Layout keyboard DLLs from `keyboard/out/` when they are built (see [keyboard/README.md](keyboard/README.md); CI builds them with MSVC).
- `yorget --screenshot <dir>` renders the README screenshots. CI does this on every push and commits them to `docs/screenshots`.

| File | What it does |
|---|---|
| `src/main.rs` | Entry point, window settings, screenshot mode |
| `src/app.rs` | State, messages, update and view (RTL layout) |
| `src/theme.rs` | Colors, fonts, widget styles |
| `src/config.rs` | `yorget.json` model, defaults, categories |
| `src/installer.rs` | winget / file / URL / command / GPU install engine |
| `src/gpu.rs` | Graphics card detection |
| `src/keyboard.rs` | Installs the built-in Persian Layout keyboard |
| `keyboard/` | Source of the Persian Layout keyboard (C) and its checks |
| `src/winget_table.rs` | Parsing `winget search` output |

Font: [Vazirmatn](https://github.com/rastikerdar/vazirmatn) (OFL 1.1). Icons: [Lucide](https://lucide.dev) (ISC).
Pushing a tag `v*` builds on GitHub Actions and publishes `Yorget.zip` as a release.
