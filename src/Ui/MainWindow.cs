using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Shapes;

namespace Yorget
{
    // ------------------------------------------------------------------ view models

    public abstract class Vm : INotifyPropertyChanged
    {
        public event PropertyChangedEventHandler PropertyChanged;
        protected void Raise(params string[] names) { foreach (var n in names) PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(n)); }
    }

    public class HeaderRow { public string Title { get; set; } }

    public class NavItem : Vm
    {
        public string Name { get; set; }
        public string Category { get; set; } // null = all
        public string Icon { get; set; }
        string count;
        public string Count { get => count; set { count = value; Raise(nameof(Count)); } }
    }

    public class AppRow : Vm
    {
        public AppEntry Entry { get; }
        readonly Action<AppRow> onToggle;

        public AppRow(AppEntry e, Action<AppRow> onToggle, Action<AppRow> edit, Action<AppRow> delete)
        {
            Entry = e;
            this.onToggle = onToggle;
            EditCommand = new RelayCommand(_ => edit(this));
            DeleteCommand = new RelayCommand(_ => delete(this));
            ResetStatus();
        }

        public ICommand EditCommand { get; }
        public ICommand DeleteCommand { get; }

        public string Name => Entry.Name;
        public string Icon
        {
            get
            {
                switch (Entry.Type)
                {
                    case AppTypes.Local: return "file-box";
                    case AppTypes.Url: return "link";
                    case AppTypes.Command: return "square-terminal";
                    case AppTypes.Gpu: return "monitor";
                    default: return "package";
                }
            }
        }

        public string Subtitle
        {
            get
            {
                switch (Entry.Type)
                {
                    case AppTypes.Gpu: return "تشخیص خودکار NVIDIA، AMD و Intel";
                    case AppTypes.Winget:
                        var ids = (Entry.Source ?? "").Split(new[] { ' ' }, StringSplitOptions.RemoveEmptyEntries);
                        return ids.Length > 2 ? $"{Fa.N(ids.Length)} بسته از winget" : string.Join("، ", ids);
                    case AppTypes.Local: return Entry.Source;
                    case AppTypes.Url: return Entry.Source;
                    default: return Entry.Source;
                }
            }
        }

        public FlowDirection NameFlow => Bidi.StartsLatin(Name) ? FlowDirection.LeftToRight : FlowDirection.RightToLeft;
        public TextAlignment NameAlign => Bidi.StartsLatin(Name) ? TextAlignment.Right : TextAlignment.Left;
        public FlowDirection SubFlow => Bidi.StartsLatin(Subtitle) ? FlowDirection.LeftToRight : FlowDirection.RightToLeft;
        public TextAlignment SubAlign => Bidi.StartsLatin(Subtitle) ? TextAlignment.Right : TextAlignment.Left;

        public bool IsSelected
        {
            get => Entry.Selected;
            set { if (Entry.Selected == value) return; Entry.Selected = value; Raise(nameof(IsSelected)); onToggle(this); }
        }

        string statusText = "";
        Brush statusBrush;
        public string StatusText => statusText;
        public Brush StatusBrush => statusBrush;

        public void SetStatus(string text, string brushKey)
        {
            statusText = text ?? "";
            statusBrush = Theme.B(brushKey);
            Raise(nameof(StatusText), nameof(StatusBrush));
        }

        public void ResetStatus()
        {
            if (Entry.Type == AppTypes.Local && !File.Exists(InstallEngine.ResolvePath(Entry.Source)))
                SetStatus("فایل نصبی پیدا نشد", "Warning");
            else
                SetStatus("", "Text3");
        }

        public void Refresh() { Raise(nameof(Name), nameof(Icon), nameof(Subtitle), nameof(IsSelected), nameof(NameFlow), nameof(NameAlign), nameof(SubFlow), nameof(SubAlign)); ResetStatus(); }
    }

    // ------------------------------------------------------------------ window

    public class MainWindow : Window
    {
        YorgetConfig cfg;
        readonly List<AppRow> rows = new List<AppRow>();
        readonly ObservableCollection<object> items = new ObservableCollection<object>();
        readonly ObservableCollection<NavItem> nav = new ObservableCollection<NavItem>();
        string currentCategory; // null = all
        InstallEngine engine;
        bool running;
        readonly bool demo;

        // named elements
        readonly ListBox NavList; readonly ItemsControl AppList; readonly TextBox SearchBox, LogBox;
        readonly TextBlock TitleText, CountText, FooterText, FooterSub, InstallText, WingetText, GpuText;
        readonly Button AddButton, AllButton, NoneButton, InstallButton, StopButton, LogButton, FolderButton;
        readonly ProgressBar Progress; readonly Border LogPanel; readonly FrameworkElement EmptyState;
        readonly Ellipse WingetDot; readonly Image Logo;

        T F<T>(FrameworkElement root, string name) where T : class => (T)root.FindName(name);

        public MainWindow(YorgetConfig config = null, bool demo = false)
        {
            this.demo = demo;
            Theme.Setup(this);
            Title = "Yorget";
            Width = 1080; Height = 720;
            MinWidth = 820; MinHeight = 520;
            WindowStartupLocation = WindowStartupLocation.CenterScreen;
            try { Icon = System.Windows.Media.Imaging.BitmapFrame.Create(Theme.Res("yorget.ico")); } catch { }

            var root = (FrameworkElement)Theme.LoadXaml("MainWindow.xaml");
            Content = root;
            NavList = F<ListBox>(root, "NavList"); AppList = F<ItemsControl>(root, "AppList");
            SearchBox = F<TextBox>(root, "SearchBox"); LogBox = F<TextBox>(root, "LogBox");
            TitleText = F<TextBlock>(root, "TitleText"); CountText = F<TextBlock>(root, "CountText");
            FooterText = F<TextBlock>(root, "FooterText"); FooterSub = F<TextBlock>(root, "FooterSub");
            InstallText = F<TextBlock>(root, "InstallText"); WingetText = F<TextBlock>(root, "WingetText"); GpuText = F<TextBlock>(root, "GpuText");
            AddButton = F<Button>(root, "AddButton"); AllButton = F<Button>(root, "AllButton"); NoneButton = F<Button>(root, "NoneButton");
            InstallButton = F<Button>(root, "InstallButton"); StopButton = F<Button>(root, "StopButton"); LogButton = F<Button>(root, "LogButton");
            FolderButton = F<Button>(root, "FolderButton");
            Progress = F<ProgressBar>(root, "Progress"); LogPanel = F<Border>(root, "LogPanel"); EmptyState = F<FrameworkElement>(root, "EmptyState");
            WingetDot = F<Ellipse>(root, "WingetDot"); Logo = F<Image>(root, "Logo");

            Logo.Source = Theme.Logo();
            NavList.ItemsSource = nav;
            AppList.ItemsSource = items;

            NavList.SelectionChanged += (s, e) => { if (NavList.SelectedItem is NavItem n) { currentCategory = n.Category; Rebuild(); } };
            SearchBox.TextChanged += (s, e) => Rebuild();
            AddButton.Click += (s, e) => AddApp();
            AllButton.Click += (s, e) => SetVisibleChecked(true);
            NoneButton.Click += (s, e) => SetVisibleChecked(false);
            InstallButton.Click += async (s, e) => await InstallSelectedAsync();
            StopButton.Click += (s, e) => { if (engine != null) { engine.Cancel = true; StopButton.IsEnabled = false; FooterSub.Text = "بعد از اتمام مورد فعلی متوقف می‌شود."; } };
            LogButton.Click += (s, e) => ToggleLog();
            FolderButton.Click += (s, e) => OpenInstallers();
            AppList.PreviewMouseLeftButtonUp += OnRowClick;
            AppList.MouseDoubleClick += (s, e) => { if (RowFrom(e.OriginalSource) is AppRow r) EditApp(r); };
            PreviewKeyDown += (s, e) =>
            {
                if (e.Key == Key.F && Keyboard.Modifiers == ModifierKeys.Control) { SearchBox.Focus(); SearchBox.SelectAll(); e.Handled = true; }
                if (e.Key == Key.Escape && SearchBox.IsKeyboardFocused) { SearchBox.Text = ""; e.Handled = true; }
            };
            Closing += OnClosing;

            if (config != null) cfg = config;
            else LoadConfig();
            BuildRows();
            BuildNav();
            NavList.SelectedIndex = 0;
            UpdateCounts();
            if (!demo) Loaded += async (s, e) => await DetectSystemAsync();
        }

        // ------------------------------------------------------------------ data

        void LoadConfig()
        {
            ConfigStore.EnsureFolders();
            try { cfg = ConfigStore.Load(); }
            catch (Exception ex)
            {
                try { File.Copy(ConfigStore.ConfigPath, ConfigStore.ConfigPath + ".bak", true); } catch { }
                cfg = ConfigStore.Defaults();
                Save();
                Dispatcher.BeginInvoke(new Action(() =>
                    Dialog.Info(this, "لیست قبلی خوانده نشد", "فایل yorget.json خراب بود. یک نسخه پشتیبان با پسوند bak ساخته شد و لیست پیش‌فرض بارگذاری شد.\n\n" + ex.Message)));
            }
            Log("لیست از این فایل خوانده شد: " + ConfigStore.ConfigPath);
        }

        void Save()
        {
            if (demo) return;
            try { ConfigStore.Save(cfg); }
            catch (Exception ex) { Log("ذخیره لیست ناموفق بود: " + ex.Message); }
        }

        void BuildRows()
        {
            rows.Clear();
            foreach (var a in cfg.Apps) rows.Add(new AppRow(a, OnToggled, EditApp, DeleteApp));
        }

        IEnumerable<string> Categories => cfg.Apps.Select(a => a.Category ?? "سایر").Distinct().OrderBy(SortKey, StringComparer.Ordinal);

        void BuildNav()
        {
            var keep = currentCategory;
            nav.Clear();
            nav.Add(new NavItem { Name = "همه برنامه‌ها", Category = null, Icon = "layout-grid" });
            foreach (var c in Categories) nav.Add(new NavItem { Name = StripNumber(c), Category = c, Icon = "folder" });
            var sel = nav.FirstOrDefault(n => n.Category == keep) ?? nav[0];
            NavList.SelectedItem = sel;
        }

        /// <summary>"۲. پیش‌نیازها" → "پیش‌نیازها" (numbers only control the order).</summary>
        public static string StripNumber(string c)
        {
            if (string.IsNullOrEmpty(c)) return c;
            int i = 0;
            while (i < c.Length && (char.IsDigit(c[i]))) i++;
            if (i > 0 && i < c.Length && (c[i] == '.' || c[i] == '-' || c[i] == ')')) return c.Substring(i + 1).Trim();
            return c;
        }

        /// <summary>Leading order number of a category ("۴. ابزارها" → 4), or 0.</summary>
        public static int LeadingNumber(string c)
        {
            if (string.IsNullOrEmpty(c)) return 0;
            int n = 0, i = 0;
            while (i < c.Length && char.IsDigit(c[i])) { n = n * 10 + (int)char.GetNumericValue(c[i]); i++; }
            return n;
        }

        /// <summary>Sort key: numbered categories by number, then the rest by name.</summary>
        public static string SortKey(string c)
        {
            int n = LeadingNumber(c);
            return (n > 0 ? n.ToString("D4") : "9999") + StripNumber(c);
        }

        void Rebuild()
        {
            var q = (SearchBox.Text ?? "").Trim();
            IEnumerable<AppRow> visible = rows;
            if (currentCategory != null) visible = visible.Where(r => (r.Entry.Category ?? "سایر") == currentCategory);
            if (q.Length > 0)
                visible = visible.Where(r => (r.Entry.Name ?? "").IndexOf(q, StringComparison.OrdinalIgnoreCase) >= 0
                                          || (r.Entry.Source ?? "").IndexOf(q, StringComparison.OrdinalIgnoreCase) >= 0);
            var list = visible.ToList();

            items.Clear();
            if (currentCategory == null)
            {
                foreach (var g in list.GroupBy(r => r.Entry.Category ?? "سایر").OrderBy(g => SortKey(g.Key), StringComparer.Ordinal))
                {
                    items.Add(new HeaderRow { Title = StripNumber(g.Key) });
                    foreach (var r in g) items.Add(r);
                }
            }
            else foreach (var r in list) items.Add(r);

            EmptyState.Visibility = list.Count == 0 ? Visibility.Visible : Visibility.Collapsed;
            TitleText.Text = currentCategory == null ? "همه برنامه‌ها" : StripNumber(currentCategory);
            UpdateCounts();
        }

        void UpdateCounts()
        {
            foreach (var n in nav)
            {
                var r = n.Category == null ? rows : rows.Where(x => (x.Entry.Category ?? "سایر") == n.Category).ToList();
                n.Count = Fa.N(r.Count(x => x.IsSelected)) + " از " + Fa.N(r.Count);
            }
            var scope = currentCategory == null ? rows : rows.Where(x => (x.Entry.Category ?? "سایر") == currentCategory).ToList();
            CountText.Text = $"{Fa.N(scope.Count(x => x.IsSelected))} از {Fa.N(scope.Count)} انتخاب شده";

            if (running) return;
            int sel = rows.Count(r => r.IsSelected);
            InstallText.Text = sel == 0 ? "نصب" : $"نصب {Fa.N(sel)} برنامه";
            InstallButton.IsEnabled = sel > 0;
            if (string.IsNullOrEmpty(lastSummary))
            {
                FooterText.Text = sel == 0 ? "برنامه‌ای انتخاب نشده" : $"{Fa.N(sel)} برنامه آماده نصب";
                FooterSub.Text = "به ترتیب دسته‌ها نصب می‌شوند. برنامه‌هایی که از قبل نصب‌اند رد می‌شوند.";
            }
        }

        string lastSummary;

        void OnToggled(AppRow r)
        {
            Save();
            UpdateCounts();
        }

        // ------------------------------------------------------------------ list interactions

        static AppRow RowFrom(object source)
        {
            var d = source as DependencyObject;
            while (d != null)
            {
                if (d is FrameworkElement fe && fe.DataContext is AppRow r) return r;
                d = d is Visual || d is System.Windows.Media.Media3D.Visual3D ? VisualTreeHelper.GetParent(d) : LogicalTreeHelper.GetParent(d);
            }
            return null;
        }

        void OnRowClick(object sender, MouseButtonEventArgs e)
        {
            // clicking anywhere on a row toggles it, except on its buttons / checkbox
            var d = e.OriginalSource as DependencyObject;
            while (d != null && !(d is ItemsControl))
            {
                if (d is ButtonBase) return;
                d = d is Visual ? VisualTreeHelper.GetParent(d) : LogicalTreeHelper.GetParent(d);
            }
            if (e.ClickCount > 1) return;
            if (RowFrom(e.OriginalSource) is AppRow r && !running) r.IsSelected = !r.IsSelected;
        }

        void SetVisibleChecked(bool v)
        {
            if (running) return;
            foreach (var r in items.OfType<AppRow>()) { r.Entry.Selected = v; r.Refresh(); }
            Save();
            UpdateCounts();
        }

        void AddApp()
        {
            if (running) return;
            var e = new AppEntry { Type = AppTypes.Winget, Selected = true, Category = currentCategory ?? Categories.LastOrDefault() };
            var w = new EditWindow(e, Categories, true) { Owner = this };
            if (w.ShowDialog() != true) return;
            cfg.Apps.Add(w.Result);
            Save();
            BuildRows(); BuildNav(); Rebuild();
        }

        void EditApp(AppRow r)
        {
            if (running) return;
            var w = new EditWindow(r.Entry.Clone(), Categories, false) { Owner = this };
            if (w.ShowDialog() != true) return;
            var i = cfg.Apps.IndexOf(r.Entry);
            cfg.Apps[i] = w.Result;
            Save();
            BuildRows(); BuildNav(); Rebuild();
        }

        void DeleteApp(AppRow r)
        {
            if (running) return;
            if (!Dialog.Confirm(this, $"حذف «{r.Name}»", "این برنامه از لیست شما حذف می‌شود.", "حذف")) return;
            cfg.Apps.Remove(r.Entry);
            Save();
            BuildRows(); BuildNav(); Rebuild();
        }

        void OpenInstallers()
        {
            ConfigStore.EnsureFolders();
            try { Process.Start("explorer.exe", "\"" + ConfigStore.InstallersDir + "\""); } catch { }
        }

        void ToggleLog()
        {
            LogPanel.Visibility = LogPanel.Visibility == Visibility.Visible ? Visibility.Collapsed : Visibility.Visible;
            if (LogPanel.Visibility == Visibility.Visible) LogBox.ScrollToEnd();
        }

        public void Log(string s)
        {
            if (!Dispatcher.CheckAccess()) { Dispatcher.BeginInvoke(new Action<string>(Log), s); return; }
            LogBox.AppendText($"{DateTime.Now:HH:mm:ss}  {s}{Environment.NewLine}");
            LogBox.ScrollToEnd();
        }

        // ------------------------------------------------------------------ system info

        async Task DetectSystemAsync()
        {
            var eng = new InstallEngine();
            var wv = await Task.Run(() => eng.WingetVersion());
            SetWinget(wv);
            var gpus = await Task.Run(() => Gpu.Detect());
            SetGpu(gpus.Count == 0 ? "کارت گرافیک نامشخص" : string.Join(" + ", gpus.Select(g => g.Name)));
        }

        public void SetWinget(string version)
        {
            WingetText.Text = version != null ? "winget " + version : "winget پیدا نشد";
            WingetDot.Fill = Theme.B(version != null ? "Success" : "Warning");
            WingetText.ToolTip = version != null ? null : "هنگام نصب برای فعال‌سازی آن تلاش می‌شود.";
        }

        public void SetGpu(string text) { GpuText.Text = text; GpuText.ToolTip = text; }

        // ------------------------------------------------------------------ install

        void SetRunning(bool r)
        {
            running = r;
            StopButton.Visibility = r ? Visibility.Visible : Visibility.Collapsed;
            StopButton.IsEnabled = r;
            InstallButton.Visibility = r ? Visibility.Collapsed : Visibility.Visible;
            Progress.Visibility = r ? Visibility.Visible : Visibility.Collapsed;
            AddButton.IsEnabled = AllButton.IsEnabled = NoneButton.IsEnabled = !r;
        }

        async Task InstallSelectedAsync()
        {
            var ordered = rows.Where(r => r.IsSelected)
                              .OrderBy(r => SortKey(r.Entry.Category ?? "سایر"), StringComparer.Ordinal)
                              .ThenBy(r => cfg.Apps.IndexOf(r.Entry))
                              .ToList();
            if (ordered.Count == 0) return;

            lastSummary = null;
            foreach (var r in rows) r.ResetStatus();
            foreach (var r in ordered) r.SetStatus("در صف", "Text3");

            engine = new InstallEngine();
            engine.Log += Log;
            SetRunning(true);
            Progress.Minimum = 0; Progress.Maximum = ordered.Count; Progress.Value = 0;
            Log("—— شروع نصب ——");

            bool needsWinget = ordered.Any(r => r.Entry.Type == AppTypes.Winget || r.Entry.Type == AppTypes.Gpu);
            bool wingetOk = true;
            if (needsWinget)
            {
                FooterText.Text = "بررسی winget";
                FooterSub.Text = "";
                wingetOk = await Task.Run(() => engine.EnsureWinget());
                SetWinget(wingetOk ? await Task.Run(() => engine.WingetVersion()) : null);
            }

            var counts = new Dictionary<InstallResult, int>();
            int n = 0;
            foreach (var r in ordered)
            {
                if (engine.Cancel) { r.SetStatus("لغو شد", "Text3"); continue; }
                n++;
                FooterText.Text = $"در حال نصب {r.Name}";
                FooterSub.Text = $"{Fa.N(n)} از {Fa.N(ordered.Count)}";
                r.SetStatus("در حال نصب", "Running");
                Log($"[{n}/{ordered.Count}] {r.Name}");

                InstallResult res;
                if (r.Entry.Type == AppTypes.Winget && !wingetOk) { Log("    رد شد: winget در دسترس نیست."); res = InstallResult.Failed; }
                else
                {
                    try { var entry = r.Entry; res = await Task.Run(() => engine.Install(entry)); }
                    catch (Exception ex) { Log("    " + ex.Message); res = InstallResult.Failed; }
                }
                counts[res] = Get(counts, res) + 1;
                ShowResult(r, res);
                Progress.Value = n;
            }

            SetRunning(false);
            engine = null;
            ShowSummary(counts);
        }

        static int Get(Dictionary<InstallResult, int> d, InstallResult r) => d.TryGetValue(r, out var v) ? v : 0;

        public static void ShowResult(AppRow r, InstallResult res)
        {
            switch (res)
            {
                case InstallResult.Success: r.SetStatus("نصب شد", "Success"); break;
                case InstallResult.AlreadyInstalled: r.SetStatus("از قبل نصب بود", "Text3"); break;
                case InstallResult.RebootRequired: r.SetStatus("نصب شد، ری‌استارت لازم است", "Success"); break;
                case InstallResult.ManualAction: r.SetStatus("نیاز به اقدام دستی", "Warning"); break;
                case InstallResult.Skipped: r.SetStatus("لغو شد", "Text3"); break;
                default: r.SetStatus("ناموفق", "Danger"); break;
            }
        }

        void ShowSummary(Dictionary<InstallResult, int> c)
        {
            var parts = new List<string>();
            int ok = Get(c, InstallResult.Success) + Get(c, InstallResult.RebootRequired);
            if (ok > 0) parts.Add($"{Fa.N(ok)} نصب شد");
            if (Get(c, InstallResult.AlreadyInstalled) > 0) parts.Add($"{Fa.N(Get(c, InstallResult.AlreadyInstalled))} از قبل نصب بود");
            if (Get(c, InstallResult.ManualAction) > 0) parts.Add($"{Fa.N(Get(c, InstallResult.ManualAction))} نیاز به اقدام دستی");
            if (Get(c, InstallResult.Failed) > 0) parts.Add($"{Fa.N(Get(c, InstallResult.Failed))} ناموفق");
            if (Get(c, InstallResult.Skipped) > 0) parts.Add($"{Fa.N(Get(c, InstallResult.Skipped))} لغو شد");
            lastSummary = string.Join(" · ", parts);
            FooterText.Text = "نصب تمام شد";
            FooterSub.Text = lastSummary
                + (Get(c, InstallResult.RebootRequired) > 0 ? " · ویندوز را ری‌استارت کنید" : "")
                + (Get(c, InstallResult.Failed) > 0 ? " · جزئیات در گزارش" : "");
            Log("—— پایان ——  " + lastSummary);
            if (Get(c, InstallResult.Failed) > 0 && LogPanel.Visibility != Visibility.Visible) ToggleLog();
            int sel = rows.Count(r => r.IsSelected);
            InstallText.Text = $"نصب {Fa.N(sel)} برنامه";
            InstallButton.IsEnabled = sel > 0;
        }

        void OnClosing(object sender, CancelEventArgs e)
        {
            if (!running || demo) return;
            if (!Dialog.Confirm(this, "نصب در حال انجام است", "اگر خارج شوید، برنامه‌ای که در حال نصب است ممکن است ناقص بماند.", "خروج"))
                e.Cancel = true;
        }

        // ------------------------------------------------------------------ demo (screenshots)

        public void DemoState(bool installing, bool showLog)
        {
            SetWinget("v1.12.350");
            SetGpu("NVIDIA GeForce RTX 4060");
            if (!installing) return;
            var sel = rows.Where(r => r.IsSelected).ToList();
            var results = new[] { InstallResult.ManualAction, InstallResult.Success, InstallResult.AlreadyInstalled, InstallResult.Success, InstallResult.RebootRequired, InstallResult.Success };
            for (int i = 0; i < sel.Count; i++)
            {
                if (i < results.Length) ShowResult(sel[i], results[i]);
                else if (i == results.Length) sel[i].SetStatus("در حال نصب", "Running");
                else sel[i].SetStatus("در صف", "Text3");
            }
            SetRunning(true);
            Progress.Maximum = sel.Count; Progress.Value = results.Length;
            FooterText.Text = $"در حال نصب {sel[results.Length].Name}";
            FooterSub.Text = $"{Fa.N(results.Length + 1)} از {Fa.N(sel.Count)}";
            Log("[7/11] Google Chrome");
            Log("    Found Google Chrome [Google.Chrome] Version 143.0.7499.110");
            Log("    This application is licensed to you by its owner.");
            Log("    Downloading https://dl.google.com/dl/chrome/install/googlechromestandaloneenterprise64.msi");
            Log("    Successfully verified installer hash");
            Log("    Starting package install...");
            if (showLog) LogPanel.Visibility = Visibility.Visible;
        }
    }
}
