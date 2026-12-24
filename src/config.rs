//! The saved list of programs (`yorget.json`, next to the executable).
//!
//! The file format is the same one the earlier C# version wrote, so existing
//! lists keep working.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::fa;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppType {
    /// One or more winget package IDs, separated by spaces.
    Winget,
    /// An installer file, usually under `Installers\`.
    Local,
    /// A direct download link to an installer.
    Url,
    /// A command line run with `cmd /c`.
    Command,
    /// Graphics driver: detected automatically.
    Gpu,
    /// The Persian Layout keyboard, built into Yorget.
    Keyboard,
}

impl AppType {
    pub const ALL: [AppType; 6] = [AppType::Winget, AppType::Local, AppType::Url, AppType::Command, AppType::Gpu, AppType::Keyboard];

    pub fn label(self) -> &'static str {
        match self {
            AppType::Winget => "winget",
            AppType::Local => "فایل نصبی",
            AppType::Url => "لینک دانلود",
            AppType::Command => "دستور",
            AppType::Gpu => "درایور گرافیک",
            AppType::Keyboard => "کیبورد فارسی",
        }
    }

    pub fn icon(self) -> crate::icons::Icon {
        use crate::icons::Icon;
        match self {
            AppType::Winget => Icon::Package,
            AppType::Local => Icon::FileBox,
            AppType::Url => Icon::Link,
            AppType::Command => Icon::Terminal,
            AppType::Gpu => Icon::Monitor,
            AppType::Keyboard => Icon::Keyboard,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AppEntry {
    pub name: String,
    #[serde(default)]
    pub category: String,
    #[serde(rename = "Type")]
    pub kind: AppType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub args: Option<String>,
    #[serde(default)]
    pub selected: bool,
}

impl AppEntry {
    pub fn source(&self) -> &str {
        self.source.as_deref().unwrap_or("")
    }

    pub fn args(&self) -> &str {
        self.args.as_deref().unwrap_or("")
    }

    /// winget IDs of a `Winget` entry.
    pub fn ids(&self) -> Vec<&str> {
        self.source()
            .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
            .filter(|s| !s.is_empty())
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Config {
    #[serde(default = "one")]
    pub version: u32,
    #[serde(default)]
    pub apps: Vec<AppEntry>,
}

fn one() -> u32 {
    1
}

// ---------------------------------------------------------------- paths

/// Folder that holds Yorget.exe (and the list, and `Installers\`).
pub fn app_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn config_path() -> PathBuf {
    app_dir().join("yorget.json")
}

pub fn installers_dir() -> PathBuf {
    app_dir().join("Installers")
}

pub fn drivers_dir() -> PathBuf {
    installers_dir().join("Drivers")
}

/// Resolves a path from the list: relative paths are relative to Yorget's folder,
/// `%VARS%` are expanded.
pub fn resolve_path(p: &str) -> PathBuf {
    let p = expand_env(p.trim().trim_matches('"'));
    let path = PathBuf::from(&p);
    if path.is_absolute() {
        path
    } else {
        app_dir().join(p.replace('\\', std::path::MAIN_SEPARATOR_STR))
    }
}

fn expand_env(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) => {
                let name = &after[..end];
                match std::env::var(name) {
                    Ok(v) if !name.is_empty() => out.push_str(&v),
                    _ => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push_str(&rest[start..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// Creates `Installers\Drivers` and a short README the first time.
pub fn ensure_folders() {
    let _ = fs::create_dir_all(drivers_dir());
    let readme = installers_dir().join("README.txt");
    if !readme.exists() {
        let text = "\u{feff}فایل نصبی برنامه‌هایی که در winget نیستند (مثل NetMod) را در همین پوشه بگذارید.\r\n\
مسیر هر فایل را در یورگت به شکل Installers\\نام-فایل.exe وارد کنید.\r\n\r\n\
درایور کارت گرافیک را در پوشه Drivers بگذارید؛ اسم فایل باید شامل nvidia یا amd یا radeon یا intel باشد.\r\n";
        let _ = fs::write(readme, text);
    }
}

// ---------------------------------------------------------------- load / save

pub fn parse(text: &str) -> Result<Config, serde_json::Error> {
    serde_json::from_str(text.trim_start_matches('\u{feff}'))
}

pub fn to_json(cfg: &Config) -> String {
    serde_json::to_string_pretty(cfg).expect("config serializes")
}

/// Loads the list; creates it with the defaults if it does not exist yet.
pub fn load() -> Result<Config, String> {
    let path = config_path();
    match fs::read_to_string(&path) {
        Ok(text) => parse(&text).map_err(|e| e.to_string()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let cfg = defaults();
            let _ = save(&cfg);
            Ok(cfg)
        }
        Err(e) => Err(e.to_string()),
    }
}

/// Writes atomically (temp file + rename) so a crash never leaves half a list.
pub fn save(cfg: &Config) -> io::Result<()> {
    let path = config_path();
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, to_json(cfg))?;
    fs::rename(&tmp, &path)
}

// ---------------------------------------------------------------- categories

/// "۴. ابزارها" → 4 ; no number → 0
pub fn leading_number(c: &str) -> u32 {
    let mut n = 0u32;
    for ch in c.chars() {
        match fa::digit_value(ch) {
            Some(d) => n = n * 10 + d,
            None => break,
        }
    }
    n
}

/// "۲. پیش‌نیازها" → "پیش‌نیازها" (the number only sets the order).
pub fn strip_number(c: &str) -> &str {
    let digits: usize = c.chars().take_while(|ch| fa::digit_value(*ch).is_some()).map(char::len_utf8).sum();
    if digits == 0 {
        return c;
    }
    let rest = &c[digits..];
    match rest.chars().next() {
        Some('.') | Some('-') | Some(')') => rest[1..].trim(),
        _ => c,
    }
}

/// Numbered categories by number, the rest after them by name.
pub fn sort_key(c: &str) -> (u32, String) {
    let n = leading_number(c);
    (if n > 0 { n } else { u32::MAX }, strip_number(c).to_string())
}

/// Categories in display / install order.
pub fn categories(cfg: &Config) -> Vec<String> {
    let mut cats: Vec<String> = Vec::new();
    for a in &cfg.apps {
        if !cats.contains(&a.category) {
            cats.push(a.category.clone());
        }
    }
    cats.sort_by_key(|c| sort_key(c));
    cats
}

/// Maps a typed category name back to the stored one ("ابزارها" → "۴. ابزارها");
/// a new name gets the next number.
pub fn resolve_category(existing: &[String], typed: &str) -> String {
    let typed = typed.trim();
    let typed = if typed.is_empty() { "سایر" } else { typed };
    if let Some(c) = existing.iter().find(|c| c.as_str() == typed || strip_number(c) == typed) {
        return c.clone();
    }
    let next = existing.iter().map(|c| leading_number(c)).max().unwrap_or(0) + 1;
    format!("{}. {}", fa::num(next as usize), typed)
}

// ---------------------------------------------------------------- defaults

fn w(cat: &str, name: &str, ids: &str, selected: bool) -> AppEntry {
    AppEntry {
        name: name.into(),
        category: cat.into(),
        kind: AppType::Winget,
        source: Some(ids.into()),
        args: None,
        selected,
    }
}

pub fn defaults() -> Config {
    const DRV: &str = "۱. درایورها";
    const RT: &str = "۲. پیش‌نیازها (Runtime)";
    const WEB: &str = "۳. مرورگر و اینترنت";
    const TOOLS: &str = "۴. ابزارها";
    const MEDIA: &str = "۵. چندرسانه‌ای";
    const OTHER: &str = "۶. سایر";

    let vc: Vec<String> = ["2005", "2008", "2010", "2012", "2013", "2015+"]
        .iter()
        .flat_map(|v| [format!("Microsoft.VCRedist.{v}.x86"), format!("Microsoft.VCRedist.{v}.x64")])
        .collect();

    Config {
        version: 1,
        apps: vec![
            AppEntry {
                name: "درایور کارت گرافیک (تشخیص خودکار NVIDIA / AMD / Intel)".into(),
                category: DRV.into(),
                kind: AppType::Gpu,
                source: None,
                args: None,
                selected: true,
            },
            w(RT, "Microsoft Visual C++ (پکیج کامل 2005 تا 2022)", &vc.join(" "), true),
            w(RT, "DirectX End-User Runtime", "Microsoft.DirectX", true),
            w(
                RT,
                ".NET Desktop Runtime (8, 9, 10)",
                "Microsoft.DotNet.DesktopRuntime.8 Microsoft.DotNet.DesktopRuntime.9 Microsoft.DotNet.DesktopRuntime.10",
                true,
            ),
            AppEntry {
                name: ".NET Framework 3.5 (فعال‌سازی از ویندوز)".into(),
                category: RT.into(),
                kind: AppType::Command,
                source: Some("DISM /Online /Enable-Feature /FeatureName:NetFx3 /All /NoRestart".into()),
                args: None,
                selected: true,
            },
            w(RT, "Microsoft XNA Framework 4.0", "Microsoft.XNARedist", false),
            w(RT, "Java Runtime (Oracle)", "Oracle.JavaRuntimeEnvironment", false),
            w(WEB, "Google Chrome", "Google.Chrome", true),
            w(WEB, "Mozilla Firefox", "Mozilla.Firefox", false),
            w(WEB, "Free Download Manager", "SoftDeluxe.FreeDownloadManager", true),
            AppEntry {
                name: "NetMod".into(),
                category: WEB.into(),
                kind: AppType::Local,
                source: Some(r"Installers\NetMod.exe".into()),
                args: None,
                selected: true,
            },
            w(WEB, "Telegram Desktop", "Telegram.TelegramDesktop", false),
            w(WEB, "AnyDesk", "AnyDesk.AnyDesk", false),
            AppEntry {
                name: "کیبورد فارسی (Persian Layout)".into(),
                category: TOOLS.into(),
                kind: AppType::Keyboard,
                source: None,
                args: None,
                selected: true,
            },
            w(TOOLS, "7-Zip", "7zip.7zip", true),
            w(TOOLS, "WinRAR", "RARLab.WinRAR", false),
            w(TOOLS, "Notepad++", "Notepad++.Notepad++", false),
            w(TOOLS, "Sumatra PDF", "SumatraPDF.SumatraPDF", false),
            w(TOOLS, "PowerToys", "Microsoft.PowerToys", false),
            w(MEDIA, "VLC Media Player", "VideoLAN.VLC", true),
            w(MEDIA, "PotPlayer", "Daum.PotPlayer", false),
            w(MEDIA, "K-Lite Codec Pack (Standard)", "CodecGuide.K-LiteCodecPack.Standard", false),
            w(OTHER, "Steam", "Valve.Steam", false),
            w(OTHER, "Discord", "Discord.Discord", false),
            w(OTHER, "Visual Studio Code", "Microsoft.VisualStudioCode", false),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_defaults() {
        let cfg = defaults();
        let back = parse(&to_json(&cfg)).unwrap();
        assert_eq!(cfg, back);
        assert_eq!(back.apps[1].ids().len(), 12);
    }

    #[test]
    fn reads_csharp_format() {
        // as written by Yorget 1.x (DataContractJsonSerializer, with BOM and escaped slashes)
        let text = "\u{feff}{\n  \"Version\": 1,\n  \"Apps\": [\n    {\n      \"Name\": \"درایور کارت گرافیک (NVIDIA \\/ AMD)\",\n      \"Category\": \"۱. درایورها\",\n      \"Type\": \"gpu\",\n      \"Selected\": true\n    },\n    {\n      \"Name\": \"NetMod\",\n      \"Category\": \"۳. مرورگر\",\n      \"Type\": \"local\",\n      \"Source\": \"Installers\\\\NetMod.exe\",\n      \"Args\": \"\\/S\",\n      \"Selected\": false\n    }\n  ]\n}";
        let cfg = parse(text).unwrap();
        assert_eq!(cfg.apps.len(), 2);
        assert_eq!(cfg.apps[0].kind, AppType::Gpu);
        assert_eq!(cfg.apps[0].name, "درایور کارت گرافیک (NVIDIA / AMD)");
        assert_eq!(cfg.apps[1].source(), r"Installers\NetMod.exe");
        assert_eq!(cfg.apps[1].args(), "/S");
    }

    #[test]
    fn category_numbers() {
        assert_eq!(leading_number("۴. ابزارها"), 4);
        assert_eq!(leading_number("12. x"), 12);
        assert_eq!(leading_number("ابزارها"), 0);
        assert_eq!(strip_number("۲. پیش‌نیازها (Runtime)"), "پیش‌نیازها (Runtime)");
        assert_eq!(strip_number("ابزارها"), "ابزارها");
        assert_eq!(strip_number("7zip"), "7zip");
    }

    #[test]
    fn category_order_and_resolve() {
        let cfg = defaults();
        let cats = categories(&cfg);
        assert_eq!(cats.first().unwrap(), "۱. درایورها");
        assert_eq!(cats.last().unwrap(), "۶. سایر");
        assert_eq!(resolve_category(&cats, "ابزارها"), "۴. ابزارها");
        assert_eq!(resolve_category(&cats, "بازی"), "۷. بازی");
        assert_eq!(resolve_category(&cats, "  "), "۶. سایر");
    }

    #[test]
    fn env_expansion() {
        std::env::set_var("YORGET_TEST_DIR", "C:\\X");
        assert_eq!(expand_env("%YORGET_TEST_DIR%\\a.exe"), "C:\\X\\a.exe");
        assert_eq!(expand_env("100% sure"), "100% sure");
    }
}
