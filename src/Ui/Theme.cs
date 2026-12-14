using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Markup;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Microsoft.Win32;

namespace Yorget
{
    /// <summary>Design tokens (light / dark) and shared resources.</summary>
    public static class Theme
    {
        public static bool Dark { get; private set; }
        public static FontFamily UiFont { get; private set; } = new FontFamily("Segoe UI");

        static readonly Dictionary<string, string> LightTokens = new Dictionary<string, string>
        {
            ["Bg"] = "#ffffff",
            ["BgSubtle"] = "#f9fafb",
            ["Hover"] = "#f5f5f5",
            ["Pressed"] = "#ebebeb",
            ["Chip"] = "#0B0A0A0A",       // rgb(10 10 10 / .045)
            ["Text"] = "#0a0a0a",
            ["TextNav"] = "#D90A0A0A",    // 85%
            ["Text2"] = "#737373",
            ["Text3"] = "#a3a3a3",
            ["Border"] = "#e5e5e5",
            ["Hairline"] = "#eeeff1",
            ["CheckBorder"] = "#d4d4d4",
            ["Primary"] = "#0a0a0a",
            ["PrimaryHover"] = "#262626",
            ["PrimaryText"] = "#ffffff",
            ["Accent"] = "#7c5ce0",
            ["Danger"] = "#e40014",
            ["Success"] = "#11c27b",
            ["Warning"] = "#fd9039",
            ["Running"] = "#7c5ce0",
            ["Overlay"] = "#59000000",
        };

        static readonly Dictionary<string, string> DarkTokens = new Dictionary<string, string>
        {
            ["Bg"] = "#111111",
            ["BgSubtle"] = "#0a0a0a",
            ["Hover"] = "#1a1a1a",
            ["Pressed"] = "#242424",
            ["Chip"] = "#12FAFAFA",
            ["Text"] = "#fafafa",
            ["TextNav"] = "#D9FAFAFA",
            ["Text2"] = "#a3a3a3",
            ["Text3"] = "#737373",
            ["Border"] = "#262626",
            ["Hairline"] = "#1f1f1f",
            ["CheckBorder"] = "#404040",
            ["Primary"] = "#fafafa",
            ["PrimaryHover"] = "#e5e5e5",
            ["PrimaryText"] = "#0a0a0a",
            ["Accent"] = "#ad91ff",
            ["Danger"] = "#ff4d5b",
            ["Success"] = "#2bd08f",
            ["Warning"] = "#fd9f55",
            ["Running"] = "#ad91ff",
            ["Overlay"] = "#80000000",
        };

        public static void Apply(Application app, bool? forceDark = null)
        {
            Dark = forceDark ?? SystemPrefersDark();
            var res = app.Resources;
            foreach (var kv in Dark ? DarkTokens : LightTokens)
            {
                var b = new SolidColorBrush((Color)ColorConverter.ConvertFromString(kv.Value));
                b.Freeze();
                res[kv.Key] = b;
            }
            UiFont = LoadFont();
            res["UiFont"] = UiFont;
            res.MergedDictionaries.Clear();
            res.MergedDictionaries.Add((ResourceDictionary)LoadXaml("Styles.xaml"));
        }

        public static Brush B(string key) => (Brush)Application.Current.Resources[key];

        static bool SystemPrefersDark()
        {
            try
            {
                using (var k = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"))
                    return k?.GetValue("AppsUseLightTheme") is int v && v == 0;
            }
            catch { return false; }
        }

        // ---------------------------------------------------------------- resources

        public static Stream Res(string name)
        {
            var asm = Assembly.GetExecutingAssembly();
            foreach (var n in asm.GetManifestResourceNames())
                if (n.EndsWith("." + name, StringComparison.OrdinalIgnoreCase) || n.Equals(name, StringComparison.OrdinalIgnoreCase))
                    return asm.GetManifestResourceStream(n);
            throw new FileNotFoundException("resource not found: " + name);
        }

        public static object LoadXaml(string name)
        {
            using (var s = Res(name)) return XamlReader.Load(s);
        }

        public static ImageSource Logo()
        {
            var img = new BitmapImage();
            using (var s = Res("logo.png"))
            {
                img.BeginInit();
                img.CacheOption = BitmapCacheOption.OnLoad;
                img.StreamSource = s;
                img.EndInit();
            }
            img.Freeze();
            return img;
        }

        /// <summary>Vazirmatn is embedded; WPF needs it on disk, so extract once to LocalAppData.</summary>
        static FontFamily LoadFont()
        {
            try
            {
                var dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Yorget", "fonts");
                Directory.CreateDirectory(dir);
                foreach (var f in new[] { "Vazirmatn-Regular.ttf", "Vazirmatn-Medium.ttf", "Vazirmatn-SemiBold.ttf" })
                {
                    var target = Path.Combine(dir, f);
                    using (var s = Res(f))
                    {
                        if (File.Exists(target) && new FileInfo(target).Length == s.Length) continue;
                        using (var fs = File.Create(target)) s.CopyTo(fs);
                    }
                }
                return new FontFamily(new Uri(dir + Path.DirectorySeparatorChar), "./#Vazirmatn, Segoe UI");
            }
            catch { return new FontFamily("Segoe UI"); }
        }

        // ---------------------------------------------------------------- window chrome

        [DllImport("dwmapi.dll")]
        static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int value, int size);

        /// <summary>Common window setup: font, RTL, dark title bar.</summary>
        public static void Setup(Window w)
        {
            w.FontFamily = UiFont;
            w.FontSize = 14;
            w.FlowDirection = FlowDirection.RightToLeft;
            w.Background = B("Bg");
            w.Foreground = B("Text");
            w.UseLayoutRounding = true;
            TextOptions.SetTextFormattingMode(w, TextFormattingMode.Ideal);
            w.SourceInitialized += (s, e) =>
            {
                try
                {
                    var h = new WindowInteropHelper(w).Handle;
                    int on = Dark ? 1 : 0;
                    DwmSetWindowAttribute(h, 20, ref on, 4);     // immersive dark mode
                    int corner = 2;
                    DwmSetWindowAttribute(h, 33, ref corner, 4); // rounded corners (Win11)
                }
                catch { }
            };
        }
    }

    /// <summary>Persian digits and small text helpers.</summary>
    public static class Fa
    {
        public static string N(int n) => D(n.ToString(CultureInfo.InvariantCulture));

        public static string D(string s)
        {
            if (s == null) return null;
            var c = s.ToCharArray();
            for (int i = 0; i < c.Length; i++)
                if (c[i] >= '0' && c[i] <= '9') c[i] = (char)('۰' + (c[i] - '0'));
            return new string(c);
        }
    }

    /// <summary>Text direction for mixed Persian / Latin strings.</summary>
    public static class Bidi
    {
        /// <summary>True when the first strong character is Latin (so the text should flow left-to-right).</summary>
        public static bool StartsLatin(string s)
        {
            if (string.IsNullOrEmpty(s)) return false;
            foreach (var c in s)
            {
                if (c >= 0x0590 && c <= 0x08FF || c >= 0xFB1D && c <= 0xFEFC) return false;
                if (char.IsLetter(c)) return true;
            }
            return false;
        }
    }

    public class RelayCommand : ICommand
    {
        readonly Action<object> run;
        public RelayCommand(Action<object> run) { this.run = run; }
        public event EventHandler CanExecuteChanged { add { } remove { } }
        public bool CanExecute(object p) => true;
        public void Execute(object p) => run(p);
    }

    /// <summary>Lucide line icon (24x24 grid, round caps), drawn at Size px in the inherited Foreground.</summary>
    public class LIcon : FrameworkElement
    {
        static readonly Dictionary<string, Geometry> Cache = new Dictionary<string, Geometry>();

        public static readonly DependencyProperty KindProperty = DependencyProperty.Register(
            nameof(Kind), typeof(string), typeof(LIcon), new FrameworkPropertyMetadata(null, FrameworkPropertyMetadataOptions.AffectsRender));
        public static readonly DependencyProperty SizeProperty = DependencyProperty.Register(
            nameof(Size), typeof(double), typeof(LIcon), new FrameworkPropertyMetadata(16.0, FrameworkPropertyMetadataOptions.AffectsMeasure | FrameworkPropertyMetadataOptions.AffectsRender));
        public static readonly DependencyProperty StrokeWidthProperty = DependencyProperty.Register(
            nameof(StrokeWidth), typeof(double), typeof(LIcon), new FrameworkPropertyMetadata(2.0, FrameworkPropertyMetadataOptions.AffectsRender));
        public static readonly DependencyProperty ForegroundProperty = System.Windows.Documents.TextElement.ForegroundProperty.AddOwner(
            typeof(LIcon), new FrameworkPropertyMetadata(Brushes.Gray, FrameworkPropertyMetadataOptions.Inherits | FrameworkPropertyMetadataOptions.AffectsRender));

        public string Kind { get => (string)GetValue(KindProperty); set => SetValue(KindProperty, value); }
        public double Size { get => (double)GetValue(SizeProperty); set => SetValue(SizeProperty, value); }
        public double StrokeWidth { get => (double)GetValue(StrokeWidthProperty); set => SetValue(StrokeWidthProperty, value); }
        public Brush Foreground { get => (Brush)GetValue(ForegroundProperty); set => SetValue(ForegroundProperty, value); }

        public LIcon()
        {
            FlowDirection = FlowDirection.LeftToRight; // icons are never mirrored
            SnapsToDevicePixels = true;
            VerticalAlignment = VerticalAlignment.Center;
            HorizontalAlignment = HorizontalAlignment.Center;
        }

        protected override Size MeasureOverride(Size available) => new Size(Size, Size);

        protected override void OnRender(DrawingContext dc)
        {
            var g = Get(Kind);
            if (g == null) return;
            double k = Size / 24.0;
            dc.PushTransform(new ScaleTransform(k, k));
            var pen = new Pen(Foreground, StrokeWidth) { StartLineCap = PenLineCap.Round, EndLineCap = PenLineCap.Round, LineJoin = PenLineJoin.Round };
            dc.DrawGeometry(null, pen, g);
            dc.Pop();
        }

        public static Geometry Get(string kind)
        {
            if (string.IsNullOrEmpty(kind)) return null;
            lock (Cache)
            {
                if (Cache.TryGetValue(kind, out var g)) return g;
                if (!Paths.TryGetValue(kind, out var d)) return null;
                g = Geometry.Parse(d);
                g.Freeze();
                Cache[kind] = g;
                return g;
            }
        }

        // Lucide icons (ISC license, lucide.dev), converted to path data.
        static readonly Dictionary<string, string> Paths = new Dictionary<string, string>
        {
            ["package"] = "M11 21.73a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73z M12 22V12 M3.29 7 L12 12 L20.71 7 M7.5 4.27 l9 5.15",
            ["file-box"] = "M14 2v5a1 1 0 0 0 1 1h5 M14.692 22H18a2 2 0 0 0 2-2V8a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 14 2H6a2 2 0 0 0-2 2v3.804 M2.264 13.752 7 16.5l4.737-2.748 M2.995 13.014A2 2 0 0 0 2 14.744v3.516a2 2 0 0 0 .996 1.73l3 1.74a2 2 0 0 0 2.008 0l3-1.74A2 2 0 0 0 12 18.26v-3.517a2 2 0 0 0-.995-1.73l-3-1.742a2 2 0 0 0-1.892-.064z M7 16.5V22",
            ["link"] = "M11 6 l1.5-1.5a5 5 0 0 1 8.415 3.51A5 5 0 0 1 19.5 11.5L18 13 M13 18 l-1.5 1.5a5 5 0 0 1-8.415-3.51A5 5 0 0 1 4.5 12.5L6 11 M9 15 l6-6",
            ["square-terminal"] = "M7 11 l2-2-2-2 M11 13h4 M5 3H19A2 2 0 0 1 21 5V19A2 2 0 0 1 19 21H5A2 2 0 0 1 3 19V5A2 2 0 0 1 5 3Z",
            ["monitor"] = "M4 3H20A2 2 0 0 1 22 5V15A2 2 0 0 1 20 17H4A2 2 0 0 1 2 15V5A2 2 0 0 1 4 3Z M8 21L16 21 M12 17L12 21",
            ["folder"] = "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z",
            ["folder-open"] = "M6 14 l1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2",
            ["layout-grid"] = "M4 3H9A1 1 0 0 1 10 4V9A1 1 0 0 1 9 10H4A1 1 0 0 1 3 9V4A1 1 0 0 1 4 3Z M15 3H20A1 1 0 0 1 21 4V9A1 1 0 0 1 20 10H15A1 1 0 0 1 14 9V4A1 1 0 0 1 15 3Z M15 14H20A1 1 0 0 1 21 15V20A1 1 0 0 1 20 21H15A1 1 0 0 1 14 20V15A1 1 0 0 1 15 14Z M4 14H9A1 1 0 0 1 10 15V20A1 1 0 0 1 9 21H4A1 1 0 0 1 3 20V15A1 1 0 0 1 4 14Z",
            ["plus"] = "M5 12h14 M12 5v14",
            ["search"] = "M21 21 l-4.34-4.34 M3 11A8 8 0 1 0 19 11A8 8 0 1 0 3 11Z",
            ["pencil"] = "M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z M15 5 l4 4",
            ["trash-2"] = "M10 11v6 M14 11v6 M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6 M3 6h18 M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2",
            ["check"] = "M20 6 9 17l-5-5",
            ["x"] = "M18 6 6 18 M6 6 l12 12",
            ["download"] = "M12 15V3 M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4 M7 10 l5 5 5-5",
            ["circle-check"] = "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z M16 9 l-5.5 5.5L8 12",
            ["circle-x"] = "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z M15 9 l-6 6 M9 9 l6 6",
            ["triangle-alert"] = "M21.73 18 l-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3 M12 9v4 M12 17h.01",
            ["loader-circle"] = "M21 12a9 9 0 1 1-6.219-8.56",
            ["info"] = "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z M12 16v-4 M12 8h.01",
            ["chevron-down"] = "M6 9 l6 6 6-6",
            ["cpu"] = "M12 20v2 M12 2v2 M17 20v2 M17 2v2 M2 12h2 M2 17h2 M2 7h2 M20 12h2 M20 17h2 M20 7h2 M7 20v2 M7 2v2 M6 4H18A2 2 0 0 1 20 6V18A2 2 0 0 1 18 20H6A2 2 0 0 1 4 18V6A2 2 0 0 1 6 4Z M9 8H15A1 1 0 0 1 16 9V15A1 1 0 0 1 15 16H9A1 1 0 0 1 8 15V9A1 1 0 0 1 9 8Z",
            ["square-pen"] = "M12 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7 M18.375 2.625a1 1 0 0 1 3 3l-9.013 9.014a2 2 0 0 1-.853.505l-2.873.84a.5.5 0 0 1-.62-.62l.84-2.873a2 2 0 0 1 .506-.852z",        };
    }
}
