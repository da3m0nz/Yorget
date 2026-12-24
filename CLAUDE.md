# Yorget

Windows app that installs a saved list of programs after a fresh Windows install. UI text is Persian (RTL).

## Stack

- **Rust only.** All development is in Rust (iced 0.14 GUI). The old C#/WPF version is gone; do not add .NET code.
- Build: `cargo build --release`. Test: `cargo test`. Windows check from Linux: `cargo check --target x86_64-pc-windows-msvc`.
- Windows-only code goes behind `cfg(windows)` so the app still builds and runs on Linux.
- HTTP uses ureq with native-tls (SChannel on Windows); avoid adding crates that need a C toolchain.

## Persian Layout keyboard

`keyboard/` holds the source of the Persian Layout keyboard (C, built with MSVC in CI by `keyboard/build-all.cmd`; `make -C keyboard` with mingw on Linux). `build.rs` embeds `keyboard/out/{x64,arm64,wow64}/kbdfapl.dll` when present; `src/keyboard.rs` installs it (AppType::Keyboard, `yorget --install-keyboard`).
- The tables must stay identical to `keyboard/tests/tables.txt`; `keyboard/tests/compare.py` checks a built DLL, `keyboard/tests/typing.ps1` checks the installed layout on Windows.
- No author or third-party names in the layout, its resources or its docs.

## Screenshots

`yorget --screenshot <dir>` writes six PNGs (light/dark × idle/installing/add-app).
On Linux: `ICED_BACKEND=tiny-skia xvfb-run -a target/debug/yorget --screenshot shots`.
CI (`.github/workflows/build.yml`, windows-latest) commits them to `docs/screenshots`.

## iced 0.14 gotchas (RTL)

- Rows are built in reading order and reversed with `rtl()`; it uses `Row::with_children`, because `Row::from_vec` does not pick up the children's `Fill` sizes, and the layout collapses.
- RTL text with `.width(Fill).align_x(Right)` disappears. Right-align with `rt(text)` instead: a `Fill` container aligned right.
- Rows inside buttons need `.width(Fill)` and `.height(Fill)` to stretch or center their content.

## Design

Calm, minimal "unslop" style (see `src/theme.rs`): one primary (black) button, accent `#7c5ce0`, Vazirmatn font, Lucide icons, status dots, sentence-case copy.
