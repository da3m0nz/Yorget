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
    /// Which default list this one has seen (see `add_new_defaults`).
    #[serde(default)]
    pub defaults: u32,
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

/// Bump when the default list gains apps: existing lists get the new ones
/// (unticked) once, see `add_new_defaults`.
pub const DEFAULTS_VERSION: u32 = 2;

pub fn defaults() -> Config {
    const DRV: &str = "۱. درایورها";
    const RT: &str = "۲. پیش‌نیازها (Runtime)";
    const WEB: &str = "۳. مرورگرها";
    const NET: &str = "۴. اینترنت و دانلود";
    const CHAT: &str = "۵. پیام‌رسان و تماس";
    const DOCS: &str = "۶. اسناد و آفیس";
    const MEDIA: &str = "۷. چندرسانه‌ای";
    const IMG: &str = "۸. عکس و طراحی";
    const TOOLS: &str = "۹. ابزارها";
    const SEC: &str = "۱۰. امنیت";
    const GAME: &str = "۱۱. بازی";
    const DEV: &str = "۱۲. برنامه‌نویسی";

    let vc: Vec<String> = ["2005", "2008", "2010", "2012", "2013", "2015+"]
        .iter()
        .flat_map(|v| [format!("Microsoft.VCRedist.{v}.x86"), format!("Microsoft.VCRedist.{v}.x64")])
        .collect();
    let other = |name: &str, cat: &str, kind: AppType, source: Option<&str>, selected: bool| AppEntry {
        name: name.into(),
        category: cat.into(),
        kind,
        source: source.map(Into::into),
        args: None,
        selected,
    };

    Config {
        version: 1,
        defaults: DEFAULTS_VERSION,
        apps: vec![
            other("درایور کارت گرافیک (تشخیص خودکار NVIDIA / AMD / Intel)", DRV, AppType::Gpu, None, true),
            w(RT, "Microsoft Visual C++ (پکیج کامل 2005 تا 2022)", &vc.join(" "), true),
            w(RT, "DirectX End-User Runtime", "Microsoft.DirectX", true),
            w(
                RT,
                ".NET Desktop Runtime (8, 9, 10)",
                "Microsoft.DotNet.DesktopRuntime.8 Microsoft.DotNet.DesktopRuntime.9 Microsoft.DotNet.DesktopRuntime.10",
                true,
            ),
            other(
                ".NET Framework 3.5 (فعال‌سازی از ویندوز)",
                RT,
                AppType::Command,
                Some("DISM /Online /Enable-Feature /FeatureName:NetFx3 /All /NoRestart"),
                true,
            ),
            w(RT, "Microsoft XNA Framework 4.0", "Microsoft.XNARedist", false),
            w(RT, "Java Runtime (Oracle)", "Oracle.JavaRuntimeEnvironment", false),
            w(WEB, "Google Chrome", "Google.Chrome", true),
            w(WEB, "Mozilla Firefox", "Mozilla.Firefox", false),
            w(WEB, "Brave", "Brave.Brave", false),
            w(WEB, "Opera", "Opera.Opera", false),
            w(NET, "Free Download Manager", "SoftDeluxe.FreeDownloadManager", true),
            w(NET, "Internet Download Manager (IDM)", "Tonec.InternetDownloadManager", false),
            other("NetMod", NET, AppType::Local, Some(r"Installers\NetMod.exe"), true),
            w(NET, "v2rayN", "2dust.v2rayN", false),
            w(NET, "Hiddify", "Hiddify.Next", false),
            w(NET, "qBittorrent", "qBittorrent.qBittorrent", false),
            w(NET, "Google Drive", "Google.GoogleDrive", false),
            w(NET, "AnyDesk", "AnyDesk.AnyDesk", false),
            w(CHAT, "Telegram Desktop", "Telegram.TelegramDesktop", false),
            w(CHAT, "Discord", "Discord.Discord", false),
            w(CHAT, "Zoom", "Zoom.Zoom", false),
            w(CHAT, "Microsoft Teams", "Microsoft.Teams", false),
            w(DOCS, "LibreOffice", "TheDocumentFoundation.LibreOffice", false),
            w(DOCS, "ONLYOFFICE", "ONLYOFFICE.DesktopEditors", false),
            w(DOCS, "Sumatra PDF", "SumatraPDF.SumatraPDF", false),
            w(DOCS, "Adobe Acrobat Reader", "Adobe.Acrobat.Reader.64-bit", false),
            w(DOCS, "Notepad++", "Notepad++.Notepad++", false),
            w(DOCS, "Obsidian", "Obsidian.Obsidian", false),
            w(MEDIA, "VLC Media Player", "VideoLAN.VLC", true),
            w(MEDIA, "PotPlayer", "Daum.PotPlayer", false),
            w(MEDIA, "MPC-HC", "clsid2.mpc-hc", false),
            w(MEDIA, "K-Lite Codec Pack (Standard)", "CodecGuide.K-LiteCodecPack.Standard", false),
            w(MEDIA, "Spotify", "Spotify.Spotify", false),
            w(MEDIA, "AIMP", "AIMP.AIMP", false),
            w(MEDIA, "foobar2000", "PeterPawlowski.foobar2000", false),
            w(MEDIA, "OBS Studio", "OBSProject.OBSStudio", false),
            w(MEDIA, "HandBrake", "HandBrake.HandBrake", false),
            w(IMG, "IrfanView", "IrfanSkiljan.IrfanView", false),
            w(IMG, "ImageGlass", "DuongDieuPhap.ImageGlass", false),
            w(IMG, "ShareX", "ShareX.ShareX", false),
            w(IMG, "Greenshot", "Greenshot.Greenshot", false),
            w(IMG, "Paint.NET", "dotPDN.PaintDotNet", false),
            w(IMG, "GIMP", "GIMP.GIMP.3", false),
            w(IMG, "Krita", "KDE.Krita", false),
            w(IMG, "Inkscape", "Inkscape.Inkscape", false),
            other("کیبورد فارسی (Persian Layout)", TOOLS, AppType::Keyboard, None, true),
            w(TOOLS, "7-Zip", "7zip.7zip", true),
            w(TOOLS, "WinRAR", "RARLab.WinRAR", false),
            w(TOOLS, "PowerToys", "Microsoft.PowerToys", false),
            w(TOOLS, "Everything (جستجوی سریع فایل)", "voidtools.Everything", false),
            w(TOOLS, "TeraCopy", "CodeSector.TeraCopy", false),
            w(TOOLS, "Revo Uninstaller", "RevoUninstaller.RevoUninstaller", false),
            w(TOOLS, "Rufus (فلش بوتیبل)", "Rufus.Rufus", false),
            w(TOOLS, "CPU-Z", "CPUID.CPU-Z", false),
            w(TOOLS, "HWiNFO", "REALiX.HWiNFO", false),
            w(TOOLS, "CrystalDiskInfo", "CrystalDewWorld.CrystalDiskInfo", false),
            w(TOOLS, "EarTrumpet (صدای جدا برای هر برنامه)", "File-New-Project.EarTrumpet", false),
            w(SEC, "Malwarebytes", "Malwarebytes.Malwarebytes", false),
            w(SEC, "Bitwarden", "Bitwarden.Bitwarden", false),
            w(SEC, "KeePassXC", "KeePassXCTeam.KeePassXC", false),
            w(GAME, "Steam", "Valve.Steam", false),
            w(GAME, "Epic Games Launcher", "EpicGames.EpicGamesLauncher", false),
            w(GAME, "EA app", "ElectronicArts.EADesktop", false),
            w(GAME, "Ubisoft Connect", "Ubisoft.Connect", false),
            w(GAME, "GOG Galaxy", "GOG.Galaxy", false),
            w(GAME, "MSI Afterburner", "Guru3D.Afterburner", false),
            w(DEV, "Visual Studio Code", "Microsoft.VisualStudioCode", false),
            w(DEV, "Git", "Git.Git", false),
            w(DEV, "Python 3", "Python.Python.3.15", false),
            w(DEV, "Node.js (LTS)", "OpenJS.NodeJS.LTS", false),
            w(DEV, "Windows Terminal", "Microsoft.WindowsTerminal", false),
            w(DEV, "Docker Desktop", "Docker.DockerDesktop", false),
        ],
    }
}

/// True when `a` and `b` install the same thing.
fn same_app(a: &AppEntry, b: &AppEntry) -> bool {
    if a.kind != b.kind {
        return a.name.trim() == b.name.trim();
    }
    match a.kind {
        AppType::Gpu | AppType::Keyboard => true,
        AppType::Winget => {
            let ids: Vec<String> = a.ids().iter().map(|s| s.to_lowercase()).collect();
            b.ids().iter().any(|id| ids.contains(&id.to_lowercase())) || a.name.trim() == b.name.trim()
        }
        _ => a.source().trim().eq_ignore_ascii_case(b.source().trim()) || a.name.trim() == b.name.trim(),
    }
}

/// Adds default apps that a list saved by an older Yorget does not have yet,
/// unticked, once per `DEFAULTS_VERSION`. A new app goes into the list's own
/// category of the same name when there is one. Returns how many were added.
pub fn add_new_defaults(cfg: &mut Config) -> usize {
    if cfg.defaults >= DEFAULTS_VERSION {
        return 0;
    }
    let mut added = 0;
    for mut d in defaults().apps {
        if cfg.apps.iter().any(|a| same_app(a, &d)) {
            continue;
        }
        if let Some(c) = categories(cfg).into_iter().find(|c| strip_number(c) == strip_number(&d.category)) {
            d.category = c;
        }
        d.selected = false;
        cfg.apps.push(d);
        added += 1;
    }
    cfg.defaults = DEFAULTS_VERSION;
    added
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_defaults_are_added_once_and_unticked() {
        let mut cfg = Config {
            version: 1,
            defaults: 0,
            apps: vec![
                w("۶. سایر", "Steam", "Valve.Steam", true),
                w("۴. ابزارها", "My 7z", "7zip.7zip", false),
            ],
        };
        let added = add_new_defaults(&mut cfg);
        assert_eq!(added, defaults().apps.len() - 2);
        assert_eq!(cfg.defaults, DEFAULTS_VERSION);
        assert!(cfg.apps[2..].iter().all(|a| !a.selected));
        // the list's own "۴. ابزارها" is reused, not a second "ابزارها"
        let winrar = cfg.apps.iter().find(|a| a.source() == "RARLab.WinRAR").unwrap();
        assert_eq!(winrar.category, "۴. ابزارها");
        assert_eq!(add_new_defaults(&mut cfg), 0);
        assert_eq!(add_new_defaults(&mut defaults()), 0);
    }

    #[test]
    fn default_ids_are_unique() {
        let cfg = defaults();
        let mut ids: Vec<String> = cfg.apps.iter().flat_map(|a| a.ids()).map(str::to_lowercase).collect();
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), n);
        assert_eq!(categories(&cfg).last().map(|c| strip_number(c)), Some("برنامه‌نویسی"));
    }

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
        assert_eq!(cats.len(), 12);
        assert_eq!(cats.last().unwrap(), "۱۲. برنامه‌نویسی");
        assert_eq!(resolve_category(&cats, "ابزارها"), "۹. ابزارها");
        assert_eq!(resolve_category(&cats, "بازی"), "۱۱. بازی");
        assert_eq!(resolve_category(&cats, "  "), "۱۳. سایر");
    }

    #[test]
    fn env_expansion() {
        std::env::set_var("YORGET_TEST_DIR", "C:\\X");
        assert_eq!(expand_env("%YORGET_TEST_DIR%\\a.exe"), "C:\\X\\a.exe");
        assert_eq!(expand_env("100% sure"), "100% sure");
    }
}
