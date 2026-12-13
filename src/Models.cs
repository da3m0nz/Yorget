using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Runtime.Serialization;
using System.Runtime.Serialization.Json;
using System.Text;

namespace Yorget
{
    public static class AppTypes
    {
        public const string Winget = "winget";
        public const string Local = "local";
        public const string Url = "url";
        public const string Command = "command";
        public const string Gpu = "gpu";

        public static readonly string[] All = { Winget, Local, Url, Command, Gpu };

        public static string Display(string type)
        {
            switch (type)
            {
                case Winget: return "winget";
                case Local: return "فایل نصبی";
                case Url: return "لینک دانلود";
                case Command: return "دستور";
                case Gpu: return "درایور گرافیک";
                default: return type;
            }
        }
    }

    [DataContract]
    public class AppEntry
    {
        [DataMember(Order = 1)] public string Name { get; set; }
        [DataMember(Order = 2)] public string Category { get; set; }

        /// <summary>winget | local | url | command | gpu</summary>
        [DataMember(Order = 3)] public string Type { get; set; }

        /// <summary>
        /// winget: one or more package IDs separated by spaces
        /// local:  path of the installer file (relative to Yorget's folder, e.g. Installers\NetMod.exe)
        /// url:    direct download link of the installer
        /// command: a command line run with cmd.exe
        /// gpu:    not used
        /// </summary>
        [DataMember(Order = 4, EmitDefaultValue = false)] public string Source { get; set; }

        /// <summary>Extra arguments for the installer (e.g. /S or /quiet for silent install).</summary>
        [DataMember(Order = 5, EmitDefaultValue = false)] public string Args { get; set; }

        [DataMember(Order = 6)] public bool Selected { get; set; }

        public AppEntry Clone() => (AppEntry)MemberwiseClone();
    }

    [DataContract]
    public class YorgetConfig
    {
        [DataMember(Order = 1)] public int Version { get; set; } = 1;
        [DataMember(Order = 2)] public List<AppEntry> Apps { get; set; } = new List<AppEntry>();
    }

    public static class ConfigStore
    {
        public static string AppDir => AppDomain.CurrentDomain.BaseDirectory;
        public static string ConfigPath => Path.Combine(AppDir, "yorget.json");
        public static string InstallersDir => Path.Combine(AppDir, "Installers");
        public static string DriversDir => Path.Combine(InstallersDir, "Drivers");

        public static YorgetConfig Load()
        {
            if (File.Exists(ConfigPath))
            {
                using (var fs = File.OpenRead(ConfigPath))
                {
                    var ser = new DataContractJsonSerializer(typeof(YorgetConfig));
                    var cfg = (YorgetConfig)ser.ReadObject(fs);
                    if (cfg.Apps == null) cfg.Apps = new List<AppEntry>();
                    return cfg;
                }
            }
            var def = Defaults();
            Save(def);
            return def;
        }

        public static void Save(YorgetConfig cfg)
        {
            var tmp = ConfigPath + ".tmp";
            using (var fs = File.Create(tmp))
            using (var writer = JsonReaderWriterFactory.CreateJsonWriter(fs, new UTF8Encoding(false), false, true, "  "))
            {
                var ser = new DataContractJsonSerializer(typeof(YorgetConfig));
                ser.WriteObject(writer, cfg);
                writer.Flush();
            }
            if (File.Exists(ConfigPath)) File.Replace(tmp, ConfigPath, null);
            else File.Move(tmp, ConfigPath);
        }

        public static void EnsureFolders()
        {
            try
            {
                Directory.CreateDirectory(DriversDir);
                var readme = Path.Combine(InstallersDir, "README.txt");
                if (!File.Exists(readme))
                {
                    File.WriteAllText(readme,
                        "فایل نصبی برنامه‌هایی که در winget نیستند (مثل NetMod و کیبورد فارسی) را در همین پوشه بگذارید." + Environment.NewLine +
                        "مسیر هر فایل را در Yorget به شکل Installers\\نام-فایل.exe وارد کنید." + Environment.NewLine + Environment.NewLine +
                        "درایور کارت گرافیک را در پوشه Drivers بگذارید؛ اسم فایل باید شامل nvidia یا amd یا radeon یا intel باشد." + Environment.NewLine,
                        new UTF8Encoding(true));
                }
            }
            catch { /* read-only media: ignore */ }
        }

        static AppEntry W(string cat, string name, string ids, bool sel) =>
            new AppEntry { Category = cat, Name = name, Type = AppTypes.Winget, Source = ids, Selected = sel };

        public static YorgetConfig Defaults()
        {
            const string drv = "۱. درایورها";
            const string rt = "۲. پیش‌نیازها (Runtime)";
            const string web = "۳. مرورگر و اینترنت";
            const string tools = "۴. ابزارها";
            const string media = "۵. چندرسانه‌ای";
            const string other = "۶. سایر";

            var vc = string.Join(" ", new[] { "2005", "2008", "2010", "2012", "2013", "2015+" }
                .SelectMany(v => new[] { $"Microsoft.VCRedist.{v}.x86", $"Microsoft.VCRedist.{v}.x64" }));

            return new YorgetConfig
            {
                Apps = new List<AppEntry>
                {
                    new AppEntry { Category = drv, Name = "درایور کارت گرافیک (تشخیص خودکار NVIDIA / AMD / Intel)", Type = AppTypes.Gpu, Selected = true },

                    W(rt, "Microsoft Visual C++ (پکیج کامل 2005 تا 2022)", vc, true),
                    W(rt, "DirectX End-User Runtime", "Microsoft.DirectX", true),
                    W(rt, ".NET Desktop Runtime (8, 9, 10)", "Microsoft.DotNet.DesktopRuntime.8 Microsoft.DotNet.DesktopRuntime.9 Microsoft.DotNet.DesktopRuntime.10", true),
                    new AppEntry { Category = rt, Name = ".NET Framework 3.5 (فعال‌سازی از ویندوز)", Type = AppTypes.Command,
                                   Source = "DISM /Online /Enable-Feature /FeatureName:NetFx3 /All /NoRestart", Selected = true },
                    W(rt, "Microsoft XNA Framework 4.0", "Microsoft.XNARedist", false),
                    W(rt, "Java Runtime (Oracle)", "Oracle.JavaRuntimeEnvironment", false),

                    W(web, "Google Chrome", "Google.Chrome", true),
                    W(web, "Mozilla Firefox", "Mozilla.Firefox", false),
                    W(web, "Free Download Manager", "SoftDeluxe.FreeDownloadManager", true),
                    new AppEntry { Category = web, Name = "NetMod", Type = AppTypes.Local, Source = @"Installers\NetMod.exe", Selected = true },
                    W(web, "Telegram Desktop", "Telegram.TelegramDesktop", false),
                    W(web, "AnyDesk", "AnyDesk.AnyDesk", false),

                    new AppEntry { Category = tools, Name = "کیبورد فارسی", Type = AppTypes.Local, Source = @"Installers\PersianKeyboard.exe", Selected = true },
                    W(tools, "7-Zip", "7zip.7zip", true),
                    W(tools, "WinRAR", "RARLab.WinRAR", false),
                    W(tools, "Notepad++", "Notepad++.Notepad++", false),
                    W(tools, "Sumatra PDF", "SumatraPDF.SumatraPDF", false),
                    W(tools, "PowerToys", "Microsoft.PowerToys", false),

                    W(media, "VLC Media Player", "VideoLAN.VLC", true),
                    W(media, "PotPlayer", "Daum.PotPlayer", false),
                    W(media, "K-Lite Codec Pack (Standard)", "CodecGuide.K-LiteCodecPack.Standard", false),

                    W(other, "Steam", "Valve.Steam", false),
                    W(other, "Discord", "Discord.Discord", false),
                    W(other, "Visual Studio Code", "Microsoft.VisualStudioCode", false),
                }
            };
        }
    }
}
