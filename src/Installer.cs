using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Management;
using System.Net;
using System.Text;

namespace Yorget
{
    public enum InstallResult { Success, AlreadyInstalled, RebootRequired, Failed, Skipped, ManualAction }

    public class GpuInfo
    {
        public string Name;
        public string Vendor; // nvidia | amd | intel | other
    }

    public static class Gpu
    {
        public static List<GpuInfo> Detect()
        {
            var list = new List<GpuInfo>();
            try
            {
                using (var s = new ManagementObjectSearcher("SELECT Name, PNPDeviceID FROM Win32_VideoController"))
                {
                    foreach (ManagementObject mo in s.Get())
                    {
                        var name = (mo["Name"] as string ?? "").Trim();
                        var pnp = (mo["PNPDeviceID"] as string ?? "").ToUpperInvariant();
                        string vendor = "other";
                        if (pnp.Contains("VEN_10DE") || name.IndexOf("nvidia", StringComparison.OrdinalIgnoreCase) >= 0) vendor = "nvidia";
                        else if (pnp.Contains("VEN_1002") || pnp.Contains("VEN_1022") || name.IndexOf("radeon", StringComparison.OrdinalIgnoreCase) >= 0 || name.IndexOf("amd", StringComparison.OrdinalIgnoreCase) >= 0) vendor = "amd";
                        else if (pnp.Contains("VEN_8086") || name.IndexOf("intel", StringComparison.OrdinalIgnoreCase) >= 0) vendor = "intel";
                        // Skip virtual/remote display adapters
                        if (vendor == "other" && !pnp.StartsWith("PCI")) continue;
                        list.Add(new GpuInfo { Name = name, Vendor = vendor });
                    }
                }
            }
            catch { }
            return list;
        }
    }

    public class InstallEngine
    {
        public event Action<string> Log;
        public volatile bool Cancel;

        // winget / installer exit codes that mean "fine"
        const int WingetAlreadyInstalled = unchecked((int)0x8A150061);
        const int WingetNoApplicableUpgrade = unchecked((int)0x8A15002B);
        const int WingetRebootToFinish = unchecked((int)0x8A150109);
        const int WingetRebootToInstall = unchecked((int)0x8A15010A);
        const int WingetNotFound = unchecked((int)0x8A150014);

        void L(string s) => Log?.Invoke(s);

        // ---------------- winget availability ----------------

        public string WingetVersion()
        {
            try
            {
                var r = Run("winget", "--version", false, out var outp);
                if (r == 0) return outp.Trim();
            }
            catch { }
            return null;
        }

        /// <summary>On a fresh Windows 10/11, winget sometimes is not registered yet. Try to register it.</summary>
        public bool EnsureWinget()
        {
            if (WingetVersion() != null) return true;
            L("winget پیدا نشد؛ تلاش برای فعال‌سازی App Installer ...");
            try
            {
                Run("powershell.exe",
                    "-NoProfile -ExecutionPolicy Bypass -Command \"Add-AppxPackage -RegisterByFamilyName -MainPackage Microsoft.DesktopAppInstaller_8wekyb3d8bbwe\"",
                    true, out _);
            }
            catch (Exception ex) { L("  " + ex.Message); }

            // winget alias may not be on PATH of this process yet
            var alias = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), @"Microsoft\WindowsApps");
            var path = Environment.GetEnvironmentVariable("PATH") ?? "";
            if (!path.Split(';').Any(p => string.Equals(p.TrimEnd('\\'), alias, StringComparison.OrdinalIgnoreCase)))
                Environment.SetEnvironmentVariable("PATH", path + ";" + alias);

            var v = WingetVersion();
            if (v != null) { L("winget فعال شد: " + v); return true; }
            L("winget در دسترس نیست. از Microsoft Store برنامه «App Installer» را نصب/به‌روز کنید، یا ویندوز را آپدیت کنید.");
            return false;
        }

        // ---------------- main entry ----------------

        public InstallResult Install(AppEntry e)
        {
            switch (e.Type)
            {
                case AppTypes.Winget: return InstallWinget(e);
                case AppTypes.Local: return InstallLocal(ResolvePath(e.Source), e.Args);
                case AppTypes.Url: return InstallUrl(e);
                case AppTypes.Command: return InstallCommand(e);
                case AppTypes.Gpu: return InstallGpu();
                default:
                    L("نوع ناشناخته: " + e.Type);
                    return InstallResult.Failed;
            }
        }

        public static string ResolvePath(string p)
        {
            if (string.IsNullOrWhiteSpace(p)) return p;
            p = Environment.ExpandEnvironmentVariables(p.Trim().Trim('"'));
            return Path.IsPathRooted(p) ? p : Path.GetFullPath(Path.Combine(ConfigStore.AppDir, p));
        }

        // ---------------- winget ----------------

        InstallResult InstallWinget(AppEntry e)
        {
            var ids = (e.Source ?? "").Split(new[] { ' ', ',', ';', '\t', '\n', '\r' }, StringSplitOptions.RemoveEmptyEntries);
            if (ids.Length == 0) { L("شناسه winget خالی است."); return InstallResult.Failed; }

            var results = new List<InstallResult>();
            foreach (var id in ids)
            {
                if (Cancel) return InstallResult.Skipped;
                if (ids.Length > 1) L("  → " + id);
                results.Add(InstallOneWinget(id, e.Args));
            }
            if (results.Contains(InstallResult.Failed)) return InstallResult.Failed;
            if (results.Contains(InstallResult.RebootRequired)) return InstallResult.RebootRequired;
            if (results.All(r => r == InstallResult.AlreadyInstalled)) return InstallResult.AlreadyInstalled;
            return InstallResult.Success;
        }

        InstallResult InstallOneWinget(string id, string extraArgs)
        {
            // Already installed?
            int lc = Run("winget", $"list --id {Q(id)} -e --accept-source-agreements", false, out var listOut);
            if (lc == 0 && listOut.IndexOf(id, StringComparison.OrdinalIgnoreCase) >= 0)
            {
                L("    از قبل نصب است.");
                return InstallResult.AlreadyInstalled;
            }

            var args = $"install --id {Q(id)} -e --source winget --silent --accept-package-agreements --accept-source-agreements";
            if (!string.IsNullOrWhiteSpace(extraArgs)) args += " --override " + Q(extraArgs);
            int code = Run("winget", args, true, out _);

            if (code == 0) return InstallResult.Success;
            if (code == WingetAlreadyInstalled || code == WingetNoApplicableUpgrade) return InstallResult.AlreadyInstalled;
            if (code == WingetRebootToFinish || code == WingetRebootToInstall || code == 3010 || code == 1641) return InstallResult.RebootRequired;
            if (code == WingetNotFound) L($"    بسته «{id}» در winget پیدا نشد.");
            L($"    خطا (کد 0x{code:X8})");
            return InstallResult.Failed;
        }

        // ---------------- local installer ----------------

        public InstallResult InstallLocal(string path, string args)
        {
            if (string.IsNullOrWhiteSpace(path) || !File.Exists(path))
            {
                L("    فایل پیدا نشد: " + path);
                L("    فایل نصبی را در پوشه Installers کنار Yorget بگذارید.");
                return InstallResult.Failed;
            }

            string exe, a;
            var ext = Path.GetExtension(path).ToLowerInvariant();
            switch (ext)
            {
                case ".msi":
                    exe = "msiexec.exe"; a = $"/i {Q(path)} " + (args ?? ""); break;
                case ".msix":
                case ".msixbundle":
                case ".appx":
                case ".appxbundle":
                    exe = "powershell.exe"; a = $"-NoProfile -ExecutionPolicy Bypass -Command \"Add-AppxPackage -Path '{path.Replace("'", "''")}'\""; break;
                case ".ps1":
                    exe = "powershell.exe"; a = $"-NoProfile -ExecutionPolicy Bypass -File {Q(path)} " + (args ?? ""); break;
                case ".bat":
                case ".cmd":
                    exe = "cmd.exe"; a = $"/c \"{Q(path)} {args}\""; break;
                case ".reg":
                    exe = "reg.exe"; a = $"import {Q(path)}"; break;
                default:
                    exe = path; a = args ?? ""; break;
            }

            L("    اجرا: " + Path.GetFileName(path) + (string.IsNullOrWhiteSpace(args) ? "" : " " + args));
            int code;
            try
            {
                var psi = new ProcessStartInfo(exe, a.Trim())
                {
                    UseShellExecute = true,
                    WorkingDirectory = Path.GetDirectoryName(path)
                };
                using (var p = Process.Start(psi))
                {
                    p.WaitForExit();
                    code = p.ExitCode;
                }
            }
            catch (Exception ex)
            {
                L("    " + ex.Message);
                return InstallResult.Failed;
            }
            return FromExitCode(code);
        }

        static InstallResult FromExitCode(int code)
        {
            if (code == 0) return InstallResult.Success;
            if (code == 3010 || code == 1641) return InstallResult.RebootRequired;
            if (code == 1638) return InstallResult.AlreadyInstalled; // MSI: newer version already installed
            return InstallResult.Failed;
        }

        // ---------------- url ----------------

        InstallResult InstallUrl(AppEntry e)
        {
            var url = (e.Source ?? "").Trim();
            if (!Uri.TryCreate(url, UriKind.Absolute, out var uri)) { L("    لینک نامعتبر است."); return InstallResult.Failed; }

            var dir = Path.Combine(Path.GetTempPath(), "Yorget");
            Directory.CreateDirectory(dir);
            var file = Path.GetFileName(uri.LocalPath);
            if (string.IsNullOrWhiteSpace(file) || !Path.HasExtension(file))
                file = MakeSafe(e.Name) + ".exe";
            var target = Path.Combine(dir, file);

            L("    دانلود: " + url);
            try
            {
                using (var wc = new WebClient())
                {
                    wc.Headers[HttpRequestHeader.UserAgent] = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Yorget/1.0";
                    int last = -1;
                    wc.DownloadProgressChanged += (s, ev) =>
                    {
                        int step = ev.ProgressPercentage / 20;
                        if (step != last) { last = step; L($"    {ev.ProgressPercentage}%"); }
                    };
                    var task = wc.DownloadFileTaskAsync(uri, target);
                    while (!task.Wait(500))
                        if (Cancel) { wc.CancelAsync(); return InstallResult.Skipped; }
                }
            }
            catch (Exception ex)
            {
                L("    دانلود ناموفق: " + (ex.InnerException?.Message ?? ex.Message));
                return InstallResult.Failed;
            }
            return InstallLocal(target, e.Args);
        }

        static string MakeSafe(string s)
        {
            var sb = new StringBuilder();
            foreach (var c in s ?? "setup") sb.Append(Path.GetInvalidFileNameChars().Contains(c) ? '_' : c);
            return sb.ToString();
        }

        // ---------------- command ----------------

        InstallResult InstallCommand(AppEntry e)
        {
            if (string.IsNullOrWhiteSpace(e.Source)) { L("    دستور خالی است."); return InstallResult.Failed; }
            int code = Run("cmd.exe", "/c " + e.Source, true, out _);
            var r = FromExitCode(code);
            if (r == InstallResult.Failed) L($"    خطا (کد {code})");
            return r;
        }

        // ---------------- GPU ----------------

        InstallResult InstallGpu()
        {
            var gpus = Gpu.Detect();
            if (gpus.Count == 0)
            {
                L("    کارت گرافیکی پیدا نشد.");
                return InstallResult.Failed;
            }

            var results = new List<InstallResult>();
            foreach (var vendor in gpus.Select(g => g.Vendor).Distinct())
            {
                if (Cancel) return InstallResult.Skipped;
                var names = string.Join(", ", gpus.Where(g => g.Vendor == vendor).Select(g => g.Name));
                L($"    کارت گرافیک: {names}");

                var keywords = vendor == "nvidia" ? new[] { "nvidia", "geforce" }
                             : vendor == "amd" ? new[] { "amd", "radeon", "adrenalin" }
                             : vendor == "intel" ? new[] { "intel" }
                             : new string[0];
                if (keywords.Length == 0) { L("    سازنده ناشناخته؛ رد شد."); continue; }

                // 1) A driver installer that the user placed in Installers\Drivers
                var local = FindDriverFile(keywords);
                if (local != null)
                {
                    L("    درایور محلی پیدا شد: " + Path.GetFileName(local));
                    results.Add(InstallLocal(local, null));
                    continue;
                }

                // 2) Online
                switch (vendor)
                {
                    case "intel":
                        L("    نصب Intel Driver & Support Assistant (این ابزار درایور مناسب را پیدا و نصب می‌کند) ...");
                        var r = InstallOneWinget("Intel.IntelDriverAndSupportAssistant", null);
                        results.Add(r);
                        if (r != InstallResult.Failed) OpenUrl("https://www.intel.com/content/www/us/en/support/intel-driver-support-assistant.html");
                        break;
                    case "nvidia":
                        L("    درایور NVIDIA در winget نیست. صفحه دانلود رسمی باز می‌شود.");
                        L("    نکته: فایل درایور را یک بار دانلود و در Installers\\Drivers بگذارید تا دفعه بعد خودکار نصب شود.");
                        OpenUrl("https://www.nvidia.com/en-us/drivers/");
                        results.Add(InstallResult.ManualAction);
                        break;
                    case "amd":
                        L("    درایور AMD در winget نیست. صفحه دانلود رسمی باز می‌شود.");
                        L("    نکته: فایل درایور را یک بار دانلود و در Installers\\Drivers بگذارید تا دفعه بعد خودکار نصب شود.");
                        OpenUrl("https://www.amd.com/en/support/download/drivers.html");
                        results.Add(InstallResult.ManualAction);
                        break;
                }
            }

            if (results.Count == 0) return InstallResult.Skipped;
            if (results.Contains(InstallResult.Failed)) return InstallResult.Failed;
            if (results.Contains(InstallResult.ManualAction)) return InstallResult.ManualAction;
            if (results.Contains(InstallResult.RebootRequired)) return InstallResult.RebootRequired;
            if (results.All(x => x == InstallResult.AlreadyInstalled)) return InstallResult.AlreadyInstalled;
            return InstallResult.Success;
        }

        static string FindDriverFile(string[] keywords)
        {
            try
            {
                if (!Directory.Exists(ConfigStore.DriversDir)) return null;
                return Directory.GetFiles(ConfigStore.DriversDir)
                    .Where(f => new[] { ".exe", ".msi" }.Contains(Path.GetExtension(f).ToLowerInvariant()))
                    .Where(f => keywords.Any(k => Path.GetFileName(f).IndexOf(k, StringComparison.OrdinalIgnoreCase) >= 0))
                    .OrderByDescending(File.GetLastWriteTime)
                    .FirstOrDefault();
            }
            catch { return null; }
        }

        static void OpenUrl(string url)
        {
            try { Process.Start(new ProcessStartInfo(url) { UseShellExecute = true }); } catch { }
        }

        // ---------------- process helper ----------------

        static string Q(string s) => "\"" + (s ?? "").Replace("\"", "\\\"") + "\"";

        /// <summary>Runs a console process, captures its output (and optionally logs it). Returns exit code.</summary>
        public int Run(string file, string args, bool log, out string output)
        {
            var sb = new StringBuilder();
            var psi = new ProcessStartInfo(file, args)
            {
                UseShellExecute = false,
                CreateNoWindow = true,
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                StandardOutputEncoding = Encoding.UTF8,
                StandardErrorEncoding = Encoding.UTF8
            };
            using (var p = new Process { StartInfo = psi })
            {
                DataReceivedEventHandler h = (s, ev) =>
                {
                    if (ev.Data == null) return;
                    var line = Clean(ev.Data);
                    lock (sb) sb.AppendLine(line);
                    if (log && IsMeaningful(line)) L("    " + line);
                };
                p.OutputDataReceived += h;
                p.ErrorDataReceived += h;
                p.Start();
                p.BeginOutputReadLine();
                p.BeginErrorReadLine();
                p.WaitForExit();
                p.WaitForExit(); // flush async readers
                output = sb.ToString();
                return p.ExitCode;
            }
        }

        /// <summary>winget redraws progress with \r: keep only the last frame of the line.</summary>
        public static string Clean(string line)
        {
            var i = line.LastIndexOf('\r');
            if (i >= 0 && i < line.Length - 1) line = line.Substring(i + 1);
            return line.TrimEnd();
        }

        static bool IsMeaningful(string line)
        {
            var t = line.Trim();
            if (t.Length <= 2) return false;               // spinner chars - \ | /
            if (t.IndexOfAny(new[] { '█', '▒', '░' }) >= 0) return false; // progress bars
            return true;
        }
    }
}
