using System;
using System.IO;
using System.Linq;
using System.Net;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Threading;

namespace Yorget
{
    static class Program
    {
        [STAThread]
        static int Main(string[] args)
        {
            // TLS 1.2 / 1.3 for downloads on .NET Framework 4.8
            ServicePointManager.SecurityProtocol = SecurityProtocolType.Tls12 | (SecurityProtocolType)12288;

            var app = new Application { ShutdownMode = ShutdownMode.OnMainWindowClose };
            int shot = Array.IndexOf(args, "--screenshot");
            app.DispatcherUnhandledException += (s, e) =>
            {
                e.Handled = true;
                if (shot >= 0) { Console.Error.WriteLine(e.Exception); app.Shutdown(1); return; }
                MessageBox.Show(e.Exception.ToString(), "Yorget", MessageBoxButton.OK, MessageBoxImage.Error);
            };

            if (shot >= 0)
            {
                var dir = shot + 1 < args.Length ? args[shot + 1] : "screenshots";
                return Screenshots.Run(app, dir);
            }

            bool? dark = args.Contains("--dark") ? true : args.Contains("--light") ? (bool?)false : null;
            Theme.Apply(app, dark);
            return app.Run(new MainWindow());
        }
    }

    /// <summary>Renders the UI to PNG files (used by CI to produce README screenshots).</summary>
    static class Screenshots
    {
        public static int Run(Application app, string dir)
        {
            Directory.CreateDirectory(dir);
            int code = 0;
            app.ShutdownMode = ShutdownMode.OnExplicitShutdown;
            app.Startup += async (s, e) =>
            {
                try
                {
                    Theme.Apply(app, false);
                    await Main(dir, "light", false, false);
                    await Main(dir, "installing-light", true, true);
                    await Edit(dir, "add-app-light");
                    Theme.Apply(app, true);
                    await Main(dir, "dark", false, false);
                    await Main(dir, "installing-dark", true, true);
                    await Edit(dir, "add-app-dark");
                }
                catch (Exception ex) { Console.Error.WriteLine(ex); File.WriteAllText(Path.Combine(dir, "error.txt"), ex.ToString()); code = 1; }
                app.Shutdown(code);
            };
            app.Run();
            return code;
        }

        static async Task Main(string dir, string name, bool installing, bool log)
        {
            var w = new MainWindow(ConfigStore.Defaults(), demo: true) { Width = 1120, Height = 740, WindowStartupLocation = WindowStartupLocation.Manual, Left = 0, Top = 0, ShowActivated = false };
            w.DemoState(installing, log);
            w.Show();
            await Render(w, Path.Combine(dir, name + ".png"));
            w.Close();
        }

        static async Task Edit(string dir, string name)
        {
            var e = new AppEntry { Name = "Telegram", Type = AppTypes.Winget, Source = "Telegram", Category = "۳. مرورگر و اینترنت", Selected = true };
            var cats = ConfigStore.Defaults().Apps.Select(a => a.Category).Distinct();
            var w = new EditWindow(e, cats, true) { WindowStartupLocation = WindowStartupLocation.Manual, Left = 0, Top = 0, ShowActivated = false };
            w.ShowResults(new[]
            {
                new SearchResult { Name = "Telegram Desktop", Id = "Telegram.TelegramDesktop", Version = "6.3.4" },
                new SearchResult { Name = "Unigram", Id = "UnigramDev.Unigram", Version = "11.14" },
                new SearchResult { Name = "Telegram Desktop Beta", Id = "Telegram.TelegramDesktop.Beta", Version = "6.4.1" },
            }.ToList(), "Telegram");
            w.Show();
            await Render(w, Path.Combine(dir, name + ".png"));
            w.Close();
        }

        static async Task Render(Window w, string file)
        {
            await w.Dispatcher.InvokeAsync(() => { }, DispatcherPriority.ApplicationIdle);
            await Task.Delay(400);
            await w.Dispatcher.InvokeAsync(() => { }, DispatcherPriority.ApplicationIdle);

            var root = (FrameworkElement)w.Content;
            double width = root.ActualWidth, height = root.ActualHeight;
            const double scale = 2;
            var dv = new DrawingVisual();
            using (var dc = dv.RenderOpen())
            {
                dc.DrawRectangle(w.Background, null, new Rect(0, 0, width, height));
                // the window mirrors RTL content itself; a VisualBrush of the content does not
                if (w.FlowDirection == FlowDirection.RightToLeft) dc.PushTransform(new MatrixTransform(-1, 0, 0, 1, width, 0));
                dc.DrawRectangle(new VisualBrush(root) { Stretch = Stretch.None, ViewboxUnits = BrushMappingMode.Absolute, Viewbox = new Rect(0, 0, width, height), ViewportUnits = BrushMappingMode.Absolute, Viewport = new Rect(0, 0, width, height) }, null, new Rect(0, 0, width, height));
            }
            var bmp = new RenderTargetBitmap((int)(width * scale), (int)(height * scale), 96 * scale, 96 * scale, PixelFormats.Pbgra32);
            bmp.Render(dv);
            var enc = new PngBitmapEncoder();
            enc.Frames.Add(BitmapFrame.Create(bmp));
            using (var fs = File.Create(file)) enc.Save(fs);
            Console.WriteLine("saved " + file);
        }
    }
}
