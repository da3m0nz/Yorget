# Persian Layout

Keyboard layout for Windows (Persian, Iran). Yorget embeds the built DLLs and
installs the layout itself; no MSI or setup program is involved.

Unshifted keys are the familiar Windows Persian layout with Persian digits.
Shift adds what a Persian writer needs:

| Keys | Character |
|---|---|
| Shift+Space | ZWNJ (نیم‌فاصله) |
| Shift+G | ـٔـ (یای کوتاه: خانهٔ) |
| Shift+R / Shift+U | ٬ thousands separator / ٫ decimal separator |
| Shift+J | ـ kashida |
| Shift+5 | ٪ |
| Shift+Q W E A S D F | ـً ـْ ـٍ ـَ ـُ ـِ ـّ |
| Shift+K / Shift+L | » / « |
| Shift+H / Shift+C | آ / ژ |
| ` / Shift+` | ÷ / × |
| Shift+Z X B N V M | ة ي ك أ ؤ ء |

## Files

| File | |
|---|---|
| `persian_layout.c` | The layout tables |
| `kbdtables.h` | The `KBDTABLES` structures Windows reads |
| `persian_layout.rc` | Version info and the name shown in Windows |
| `build-all.cmd` | MSVC build of every copy Yorget embeds (x64, wow64, arm64) |
| `build.cmd` | MSVC build of one: `build.cmd x64`, `arm64`, `x86` or `wow64` (from a VS developer prompt) |
| `Makefile` | mingw-w64 build of x64, x86 and wow64, for checks on Linux |
| `tests/tables.txt` | The expected tables |
| `tests/compare.py` | Dumps a built DLL and compares it with `tables.txt` |
| `tests/typing.ps1` | After installing, asks Windows what each key types |

Builds go to `out/<arch>/kbdfapl.dll`; `cargo build` embeds whatever is there.

## What installing does

1. Copies `kbdfapl.dll` to `System32` (x64 or ARM64 build) and the WOW64 build to `SysWOW64`.
2. Adds `HKLM\SYSTEM\CurrentControlSet\Control\Keyboard Layouts\a0NN0429` with
   `Layout File`, `Layout Text` = `Persian Layout`, `Layout Display Name` and a free `Layout Id`.
3. Adds the layout to the current user's Persian input methods (`InstallLayoutOrTip`).
