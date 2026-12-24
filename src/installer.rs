//! Installs list entries: winget packages, local installers, downloads, commands
//! and the graphics driver. Runs on a worker thread; progress goes through `log`.

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::config::{self, AppEntry, AppType};
use crate::winget_table::clean_line;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Success,
    AlreadyInstalled,
    RebootRequired,
    ManualAction,
    Skipped,
    Failed,
}

// winget / installer exit codes
const WINGET_ALREADY_INSTALLED: i32 = 0x8A15_0061_u32 as i32;
const WINGET_NO_APPLICABLE_UPGRADE: i32 = 0x8A15_002B_u32 as i32;
const WINGET_REBOOT_TO_FINISH: i32 = 0x8A15_0109_u32 as i32;
const WINGET_REBOOT_TO_INSTALL: i32 = 0x8A15_010A_u32 as i32;
const WINGET_NOT_FOUND: i32 = 0x8A15_0014_u32 as i32;

pub struct Engine {
    log: Box<dyn Fn(String) + Send + Sync>,
    pub cancel: Arc<AtomicBool>,
}

impl Engine {
    pub fn new(log: impl Fn(String) + Send + Sync + 'static, cancel: Arc<AtomicBool>) -> Self {
        Self { log: Box::new(log), cancel }
    }

    fn l(&self, s: impl Into<String>) {
        (self.log)(s.into())
    }

    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    // ------------------------------------------------------------ winget availability

    /// On a fresh Windows, winget is sometimes not registered yet: try to register it.
    pub fn ensure_winget(&self) -> Option<String> {
        if let Some(v) = winget_version() {
            return Some(v);
        }
        self.l("winget پیدا نشد؛ تلاش برای فعال‌سازی App Installer ...");
        let _ = run(
            "powershell.exe",
            &["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command",
              "Add-AppxPackage -RegisterByFamilyName -MainPackage Microsoft.DesktopAppInstaller_8wekyb3d8bbwe"],
            None,
        );
        add_windowsapps_to_path();
        match winget_version() {
            Some(v) => {
                self.l(format!("winget فعال شد: {v}"));
                Some(v)
            }
            None => {
                self.l("winget در دسترس نیست. از Microsoft Store برنامه «App Installer» را نصب یا به‌روز کنید.");
                None
            }
        }
    }

    // ------------------------------------------------------------ entry point

    pub fn install(&self, e: &AppEntry) -> Outcome {
        match e.kind {
            AppType::Winget => self.install_winget(e),
            AppType::Local => self.install_file(&config::resolve_path(e.source()), e.args()),
            AppType::Url => self.install_url(e),
            AppType::Command => self.install_command(e),
            AppType::Gpu => self.install_gpu(),
            AppType::Keyboard => crate::keyboard::install(&|s| self.l(s)),
        }
    }

    // ------------------------------------------------------------ winget

    fn install_winget(&self, e: &AppEntry) -> Outcome {
        let ids = e.ids();
        if ids.is_empty() {
            self.l("شناسه winget خالی است.");
            return Outcome::Failed;
        }
        let mut results = Vec::new();
        for id in &ids {
            if self.cancelled() {
                return Outcome::Skipped;
            }
            if ids.len() > 1 {
                self.l(format!("  → {id}"));
            }
            results.push(self.install_one_winget(id, e.args()));
        }
        combine(&results)
    }

    pub fn install_one_winget(&self, id: &str, override_args: &str) -> Outcome {
        if let Ok((0, out)) = run("winget", &["list", "--id", id, "-e", "--accept-source-agreements"], None) {
            if out.to_lowercase().contains(&id.to_lowercase()) {
                self.l("    از قبل نصب است.");
                return Outcome::AlreadyInstalled;
            }
        }
        let mut args = vec![
            "install", "--id", id, "-e", "--source", "winget", "--silent",
            "--accept-package-agreements", "--accept-source-agreements",
        ];
        if !override_args.trim().is_empty() {
            args.push("--override");
            args.push(override_args.trim());
        }
        let code = match run("winget", &args, Some(&|s| self.l(format!("    {s}")))) {
            Ok((c, _)) => c,
            Err(e) => {
                self.l(format!("    {e}"));
                return Outcome::Failed;
            }
        };
        match code {
            0 => Outcome::Success,
            WINGET_ALREADY_INSTALLED | WINGET_NO_APPLICABLE_UPGRADE => Outcome::AlreadyInstalled,
            WINGET_REBOOT_TO_FINISH | WINGET_REBOOT_TO_INSTALL | 3010 | 1641 => Outcome::RebootRequired,
            c => {
                if c == WINGET_NOT_FOUND {
                    self.l(format!("    بسته «{id}» در winget پیدا نشد."));
                }
                self.l(format!("    خطا (کد 0x{:08X})", c as u32));
                Outcome::Failed
            }
        }
    }

    // ------------------------------------------------------------ installer file

    pub fn install_file(&self, path: &Path, args: &str) -> Outcome {
        if !path.is_file() {
            self.l(format!("    فایل پیدا نشد: {}", path.display()));
            self.l("    فایل نصبی را در پوشه Installers کنار یورگت بگذارید.");
            return Outcome::Failed;
        }
        let p = path.display().to_string();
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        let (program, raw): (String, String) = match ext.as_str() {
            "msi" => ("msiexec.exe".into(), format!("/i \"{p}\" {args}")),
            "msix" | "msixbundle" | "appx" | "appxbundle" => (
                "powershell.exe".into(),
                format!("-NoProfile -ExecutionPolicy Bypass -Command \"Add-AppxPackage -Path '{}'\"", p.replace('\'', "''")),
            ),
            "ps1" => ("powershell.exe".into(), format!("-NoProfile -ExecutionPolicy Bypass -File \"{p}\" {args}")),
            "bat" | "cmd" => ("cmd.exe".into(), format!("/c \"\"{p}\" {args}\"")),
            "reg" => ("reg.exe".into(), format!("import \"{p}\"")),
            _ => (p.clone(), args.to_string()),
        };
        self.l(format!(
            "    اجرا: {}{}",
            path.file_name().and_then(|n| n.to_str()).unwrap_or(""),
            if args.trim().is_empty() { String::new() } else { format!(" {}", args.trim()) }
        ));
        let mut cmd = Command::new(&program);
        raw_args(&mut cmd, raw.trim());
        if let Some(dir) = path.parent() {
            cmd.current_dir(dir);
        }
        match cmd.status() {
            Ok(s) => from_exit_code(s.code().unwrap_or(-1)),
            Err(e) => {
                self.l(format!("    {e}"));
                Outcome::Failed
            }
        }
    }

    // ------------------------------------------------------------ download

    fn install_url(&self, e: &AppEntry) -> Outcome {
        let url = e.source().trim();
        let file_name = url
            .split(['?', '#'])
            .next()
            .and_then(|u| u.rsplit('/').next())
            .filter(|n| n.contains('.'))
            .map(str::to_string)
            .unwrap_or_else(|| format!("{}.exe", safe_name(&e.name)));
        let dir = std::env::temp_dir().join("Yorget");
        let _ = std::fs::create_dir_all(&dir);
        let target = dir.join(file_name);

        self.l(format!("    دانلود: {url}"));
        match self.download(url, &target) {
            Ok(true) => self.install_file(&target, e.args()),
            Ok(false) => Outcome::Skipped,
            Err(err) => {
                self.l(format!("    دانلود ناموفق: {err}"));
                Outcome::Failed
            }
        }
    }

    fn download(&self, url: &str, target: &Path) -> Result<bool, String> {
        use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
        let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
        let agent: ureq::Agent = ureq::Agent::config_builder().tls_config(tls).build().into();
        let resp = agent
            .get(url)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Yorget/2")
            .call()
            .map_err(|e| e.to_string())?;
        let total: Option<u64> = resp
            .headers()
            .get("content-length")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok());
        let mut reader = resp.into_body().into_reader();
        let mut file = std::fs::File::create(target).map_err(|e| e.to_string())?;
        let mut buf = vec![0u8; 256 * 1024];
        let (mut done, mut last_step) = (0u64, 0u64);
        loop {
            if self.cancelled() {
                return Ok(false);
            }
            let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            std::io::Write::write_all(&mut file, &buf[..n]).map_err(|e| e.to_string())?;
            done += n as u64;
            if let Some(t) = total.filter(|t| *t > 0) {
                let step = done * 5 / t; // every 20%
                if step != last_step {
                    last_step = step;
                    self.l(format!("    {}%", done * 100 / t));
                }
            }
        }
        Ok(true)
    }

    // ------------------------------------------------------------ command

    fn install_command(&self, e: &AppEntry) -> Outcome {
        if e.source().trim().is_empty() {
            self.l("    دستور خالی است.");
            return Outcome::Failed;
        }
        let mut cmd = Command::new("cmd.exe");
        raw_args(&mut cmd, &format!("/c {}", e.source()));
        let code = match run_cmd(cmd, Some(&|s| self.l(format!("    {s}")))) {
            Ok((c, _)) => c,
            Err(err) => {
                self.l(format!("    {err}"));
                return Outcome::Failed;
            }
        };
        let r = from_exit_code(code);
        if r == Outcome::Failed {
            self.l(format!("    خطا (کد {code})"));
        }
        r
    }

    // ------------------------------------------------------------ graphics driver

    fn install_gpu(&self) -> Outcome {
        let gpus = crate::gpu::detect();
        if gpus.is_empty() {
            self.l("    کارت گرافیکی پیدا نشد.");
            return Outcome::Failed;
        }
        let mut vendors: Vec<crate::gpu::Vendor> = Vec::new();
        for g in &gpus {
            if !vendors.contains(&g.vendor) {
                vendors.push(g.vendor);
            }
        }
        let mut results = Vec::new();
        for v in vendors {
            if self.cancelled() {
                return Outcome::Skipped;
            }
            use crate::gpu::Vendor;
            let names: Vec<&str> = gpus.iter().filter(|g| g.vendor == v).map(|g| g.name.as_str()).collect();
            self.l(format!("    کارت گرافیک: {}", names.join("، ")));
            if v == Vendor::Other {
                self.l("    سازنده ناشناخته؛ رد شد.");
                continue;
            }
            // 1) a driver installer placed in Installers\Drivers
            if let Some(f) = find_driver_file(v.keywords()) {
                self.l(format!("    درایور محلی پیدا شد: {}", f.file_name().unwrap().to_string_lossy()));
                results.push(self.install_file(&f, ""));
                continue;
            }
            // 2) online
            match v {
                Vendor::Intel => {
                    self.l("    نصب Intel Driver & Support Assistant (این ابزار درایور مناسب را پیدا و نصب می‌کند) ...");
                    let r = self.install_one_winget("Intel.IntelDriverAndSupportAssistant", "");
                    if r != Outcome::Failed {
                        open_url("https://www.intel.com/content/www/us/en/support/intel-driver-support-assistant.html");
                    }
                    results.push(r);
                }
                Vendor::Nvidia | Vendor::Amd => {
                    let brand = if v == Vendor::Nvidia { "NVIDIA" } else { "AMD" };
                    self.l(format!("    درایور {brand} در winget نیست. صفحه دانلود رسمی باز می‌شود."));
                    self.l("    نکته: فایل درایور را یک بار دانلود و در Installers\\Drivers بگذارید تا دفعه بعد خودکار نصب شود.");
                    open_url(if v == Vendor::Nvidia {
                        "https://www.nvidia.com/en-us/drivers/"
                    } else {
                        "https://www.amd.com/en/support/download/drivers.html"
                    });
                    results.push(Outcome::ManualAction);
                }
                Vendor::Other => {}
            }
        }
        if results.is_empty() {
            return Outcome::Skipped;
        }
        combine(&results)
    }
}

fn combine(results: &[Outcome]) -> Outcome {
    if results.contains(&Outcome::Failed) {
        Outcome::Failed
    } else if results.contains(&Outcome::Skipped) {
        Outcome::Skipped
    } else if results.contains(&Outcome::ManualAction) {
        Outcome::ManualAction
    } else if results.contains(&Outcome::RebootRequired) {
        Outcome::RebootRequired
    } else if results.iter().all(|r| *r == Outcome::AlreadyInstalled) {
        Outcome::AlreadyInstalled
    } else {
        Outcome::Success
    }
}

fn from_exit_code(code: i32) -> Outcome {
    match code {
        0 => Outcome::Success,
        3010 | 1641 => Outcome::RebootRequired,
        1638 => Outcome::AlreadyInstalled, // MSI: a newer version is installed
        _ => Outcome::Failed,
    }
}

fn find_driver_file(keywords: &[&str]) -> Option<PathBuf> {
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(config::drivers_dir())
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
            (ext == "exe" || ext == "msi") && keywords.iter().any(|k| name.contains(k))
        })
        .map(|p| (std::fs::metadata(&p).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), p))
        .collect();
    files.sort_by(|a, b| b.0.cmp(&a.0));
    files.into_iter().next().map(|(_, p)| p)
}

fn safe_name(s: &str) -> String {
    s.chars()
        .map(|c| if "<>:\"/\\|?*".contains(c) || c.is_control() { '_' } else { c })
        .collect()
}

// ---------------------------------------------------------------- process helpers

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Passes an argument string to the program verbatim (Windows), or split on spaces elsewhere.
fn raw_args(cmd: &mut Command, raw: &str) {
    if raw.is_empty() {
        return;
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.raw_arg(raw);
    }
    #[cfg(not(windows))]
    {
        cmd.args(raw.split_whitespace());
    }
}

/// Runs a console program, returns (exit code, output). `log` receives meaningful lines.
pub fn run(program: &str, args: &[&str], log: Option<&(dyn Fn(String) + Sync)>) -> std::io::Result<(i32, String)> {
    let mut cmd = Command::new(program);
    cmd.args(args);
    run_cmd(cmd, log)
}

fn run_cmd(mut cmd: Command, log: Option<&(dyn Fn(String) + Sync)>) -> std::io::Result<(i32, String)> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn()?;
    let out = child.stdout.take().unwrap();
    let err = child.stderr.take().unwrap();
    let collected = std::sync::Mutex::new(String::new());

    let read = |r: Box<dyn Read + Send>| {
        let mut reader = BufReader::new(r);
        let mut buf = Vec::new();
        while reader.read_until(b'\n', &mut buf).map(|n| n > 0).unwrap_or(false) {
            let text = String::from_utf8_lossy(&buf).to_string();
            let line = clean_line(&text).to_string();
            collected.lock().unwrap().push_str(&format!("{line}\n"));
            if let Some(log) = log {
                if meaningful(&line) {
                    log(line.trim().to_string());
                }
            }
            buf.clear();
        }
    };
    let read = &read;
    std::thread::scope(|s| {
        s.spawn(move || read(Box::new(out)));
        s.spawn(move || read(Box::new(err)));
    });
    let status = child.wait()?;
    Ok((status.code().unwrap_or(-1), collected.into_inner().unwrap()))
}

fn meaningful(line: &str) -> bool {
    let t = line.trim();
    t.chars().count() > 2 && !t.contains(['█', '▒', '░'])
}

pub fn winget_version() -> Option<String> {
    match run("winget", &["--version"], None) {
        Ok((0, out)) => Some(out.trim().to_string()).filter(|s| !s.is_empty()),
        _ => None,
    }
}

/// Searches winget; returns (name, id, version).
pub fn winget_search(query: &str) -> Result<Vec<(String, String, String)>, String> {
    let q = query.replace('"', "");
    let (_, out) = run("winget", &["search", &q, "--source", "winget", "--accept-source-agreements"], None)
        .map_err(|e| e.to_string())?;
    Ok(crate::winget_table::parse(&out)
        .into_iter()
        .map(|r| (r[0].clone(), r[1].clone(), r.get(2).cloned().unwrap_or_default()))
        .collect())
}

fn add_windowsapps_to_path() {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let alias = format!("{local}\\Microsoft\\WindowsApps");
        let path = std::env::var("PATH").unwrap_or_default();
        if !path.split(';').any(|p| p.trim_end_matches('\\').eq_ignore_ascii_case(&alias)) {
            std::env::set_var("PATH", format!("{path};{alias}"));
        }
    }
}

pub fn open_url(url: &str) {
    #[cfg(windows)]
    {
        let _ = Command::new("explorer.exe").arg(url).spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}

pub fn open_folder(path: &Path) {
    open_url(&path.display().to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outcome_combination() {
        use Outcome::*;
        assert_eq!(combine(&[Success, AlreadyInstalled]), Success);
        assert_eq!(combine(&[AlreadyInstalled, AlreadyInstalled]), AlreadyInstalled);
        assert_eq!(combine(&[Success, RebootRequired]), RebootRequired);
        assert_eq!(combine(&[Success, Failed, RebootRequired]), Failed);
        assert_eq!(combine(&[ManualAction, Success]), ManualAction);
    }

    #[test]
    fn exit_codes() {
        assert_eq!(from_exit_code(0), Outcome::Success);
        assert_eq!(from_exit_code(3010), Outcome::RebootRequired);
        assert_eq!(from_exit_code(1638), Outcome::AlreadyInstalled);
        assert_eq!(from_exit_code(1603), Outcome::Failed);
        assert_eq!(WINGET_ALREADY_INSTALLED, -1978335135);
    }

    #[test]
    fn runs_processes() {
        #[cfg(not(windows))]
        {
            let lines = std::sync::Mutex::new(Vec::new());
            let (code, out) = run("sh", &["-c", "echo hello; echo '  ▒▒ 5%\r done' >&2; exit 3"], Some(&|l| lines.lock().unwrap().push(l))).unwrap();
            assert_eq!(code, 3);
            assert!(out.contains("hello"));
            let lines = lines.into_inner().unwrap();
            assert!(lines.contains(&"hello".to_string()));
            assert!(lines.contains(&"done".to_string()));
        }
    }
}
