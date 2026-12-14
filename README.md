<p align="center"><img src="assets/yorget-256.png" width="96" alt="Yorget"></p>

<h1 align="center">Yorget</h1>

<div dir="rtl">

**نصب خودکار برنامه‌ها بعد از نصب ویندوز.**
برنامه‌ها را یک بار انتخاب کنید؛ بعد از هر نصب ویندوز فقط Yorget را اجرا کنید و «نصب موارد انتخاب‌شده» را بزنید.

![Yorget](docs/screenshots/light.png)

<details>
<summary>تصاویر بیشتر</summary>

![در حال نصب](docs/screenshots/installing-light.png)
![افزودن برنامه](docs/screenshots/add-app-light.png)
![حالت تاریک](docs/screenshots/dark.png)
![در حال نصب، حالت تاریک](docs/screenshots/installing-dark.png)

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
- لیست شما در `yorget.json` کنار برنامه ذخیره می‌شود؛ یک بار تنظیم، برای همیشه
- برنامه‌هایی که از قبل نصب‌اند رد می‌شوند؛ اجرای دوباره بی‌خطر است
- بدون نیاز به نصب پیش‌نیاز؛ روی ویندوز ۱۰ و ۱۱ تازه‌نصب اجرا می‌شود
- حالت روشن و تاریک (همراه با تنظیم ویندوز)، جستجو در لیست، جستجوی winget داخل برنامه

## ساختار پوشه

```
Yorget/
├── Yorget.exe
├── yorget.json          ← لیست شما (خودکار ساخته می‌شود)
└── Installers/
    ├── NetMod.exe       ← فایل‌های نصبی خودتان
    ├── PersianKeyboard.exe
    └── Drivers/         ← درایور گرافیک (اسم فایل شامل nvidia / amd / intel)
```

راهنمای کامل: [docs/راهنما.txt](docs/راهنما.txt)

</div>

## Build

```bash
dotnet build src/Yorget.csproj -c Release
```

Targets .NET Framework 4.8 (preinstalled on Windows 10/11), WPF UI loaded from embedded XAML, requires administrator.
`Yorget.exe --screenshot <dir>` renders the README screenshots (CI does this on every push).

Font: [Vazirmatn](https://github.com/rastikerdar/vazirmatn) (OFL 1.1). Icons: [Lucide](https://lucide.dev) (ISC).
Pushing a tag `v*` builds on GitHub Actions and publishes `Yorget.zip` as a release.
