using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;

namespace Yorget
{
    public class SearchResult
    {
        public string Name { get; set; }
        public string Id { get; set; }
        public string Version { get; set; }
    }

    public class EditWindow : Window
    {
        public AppEntry Result { get; private set; }
        readonly AppEntry entry;
        readonly List<string> allCategories;

        /// <summary>Maps a typed category name back to the stored one ("ابزارها" → "۴. ابزارها"); new names get the next number.</summary>
        string ResolveCategory(string typed)
        {
            typed = (typed ?? "").Trim();
            if (typed.Length == 0) typed = "سایر";
            var match = allCategories.FirstOrDefault(c => c == typed || MainWindow.StripNumber(c) == typed);
            if (match != null) return match;
            int next = allCategories.Select(c => MainWindow.LeadingNumber(c)).DefaultIfEmpty(0).Max() + 1;
            return Fa.N(next) + ". " + typed;
        }

        readonly TextBlock Heading, SourceLabel, Hint, ResultsStatus;
        readonly TextBox NameBox, SourceBox, ArgsBox, CategoryBox;
        readonly Button SaveButton, SearchButton, BrowseButton;
        readonly WrapPanel TypePanel, CategoryChips;
        readonly FrameworkElement SourceBlock, ArgsBlock;
        readonly Border ResultsPanel;
        readonly ListBox ResultsList;

        T F<T>(FrameworkElement root, string name) where T : class => (T)root.FindName(name);

        public EditWindow(AppEntry e, IEnumerable<string> categories, bool isNew)
        {
            entry = e;
            Theme.Setup(this);
            Title = isNew ? "افزودن برنامه" : "ویرایش برنامه";
            Width = 560;
            SizeToContent = SizeToContent.Height;
            ResizeMode = ResizeMode.NoResize;
            ShowInTaskbar = false;
            WindowStartupLocation = WindowStartupLocation.CenterOwner;

            var root = (FrameworkElement)Theme.LoadXaml("EditWindow.xaml");
            Content = root;
            Heading = F<TextBlock>(root, "Heading"); SourceLabel = F<TextBlock>(root, "SourceLabel");
            Hint = F<TextBlock>(root, "Hint"); ResultsStatus = F<TextBlock>(root, "ResultsStatus");
            NameBox = F<TextBox>(root, "NameBox"); SourceBox = F<TextBox>(root, "SourceBox");
            ArgsBox = F<TextBox>(root, "ArgsBox"); CategoryBox = F<TextBox>(root, "CategoryBox");
            SaveButton = F<Button>(root, "SaveButton"); SearchButton = F<Button>(root, "SearchButton"); BrowseButton = F<Button>(root, "BrowseButton");
            TypePanel = F<WrapPanel>(root, "TypePanel"); CategoryChips = F<WrapPanel>(root, "CategoryChips");
            SourceBlock = F<FrameworkElement>(root, "SourceBlock"); ArgsBlock = F<FrameworkElement>(root, "ArgsBlock");
            ResultsPanel = F<Border>(root, "ResultsPanel"); ResultsList = F<ListBox>(root, "ResultsList");

            Heading.Text = Title;
            NameBox.Text = e.Name;
            SourceBox.Text = e.Source;
            ArgsBox.Text = e.Args;
            allCategories = categories.ToList();
            CategoryBox.Text = MainWindow.StripNumber(e.Category);

            foreach (var c in categories)
            {
                var chip = new Button { Content = MainWindow.StripNumber(c), Tag = c, Style = (Style)FindResource("Btn.Chip") };
                chip.Click += (s, ev) => CategoryBox.Text = MainWindow.StripNumber((string)((Button)s).Tag);
                CategoryChips.Children.Add(chip);
            }

            foreach (RadioButton rb in TypePanel.Children)
            {
                rb.IsChecked = (string)rb.Tag == (e.Type ?? AppTypes.Winget);
                rb.Checked += (s, ev) => UpdateType();
            }

            SaveButton.Click += (s, ev) => Accept();
            SearchButton.Click += async (s, ev) => await SearchAsync();
            BrowseButton.Click += (s, ev) => Browse();
            SourceBox.KeyDown += async (s, ev) => { if (ev.Key == Key.Enter && SelectedType == AppTypes.Winget) { ev.Handled = true; await SearchAsync(); } };
            ResultsList.MouseDoubleClick += (s, ev) => PickResult();
            ResultsList.KeyDown += (s, ev) => { if (ev.Key == Key.Enter) { ev.Handled = true; PickResult(); } };
            PreviewKeyDown += (s, ev) => { if (ev.Key == Key.Enter && Keyboard.Modifiers == ModifierKeys.Control) Accept(); };

            UpdateType();
            Loaded += (s, ev) => { NameBox.Focus(); NameBox.CaretIndex = NameBox.Text?.Length ?? 0; };
        }

        string SelectedType => TypePanel.Children.OfType<RadioButton>().FirstOrDefault(r => r.IsChecked == true)?.Tag as string ?? AppTypes.Winget;

        void UpdateType()
        {
            var type = SelectedType;
            SourceBlock.Visibility = type == AppTypes.Gpu ? Visibility.Collapsed : Visibility.Visible;
            ArgsBlock.Visibility = type == AppTypes.Local || type == AppTypes.Url ? Visibility.Visible : Visibility.Collapsed;
            SearchButton.Visibility = type == AppTypes.Winget ? Visibility.Visible : Visibility.Collapsed;
            BrowseButton.Visibility = type == AppTypes.Local ? Visibility.Visible : Visibility.Collapsed;
            if (type != AppTypes.Winget) ResultsPanel.Visibility = Visibility.Collapsed;

            switch (type)
            {
                case AppTypes.Winget:
                    SourceLabel.Text = "شناسه winget";
                    SourceBox.Tag = "Google.Chrome";
                    Hint.Text = "اسم برنامه را بنویسید و «جستجو» را بزنید تا شناسه پیدا شود. برای نصب چند بسته با هم، شناسه‌ها را با فاصله جدا کنید.";
                    break;
                case AppTypes.Local:
                    SourceLabel.Text = "مسیر فایل";
                    SourceBox.Tag = @"Installers\NetMod.exe";
                    Hint.Text = "فایل را در پوشه Installers کنار Yorget بگذارید تا روی ویندوز بعدی هم پیدا شود. اگر پارامتر نصب بی‌صدا را نمی‌دانید، خالی بگذارید تا نصب‌کننده عادی باز شود.";
                    break;
                case AppTypes.Url:
                    SourceLabel.Text = "لینک دانلود";
                    SourceBox.Tag = "https://example.com/setup.exe";
                    Hint.Text = "لینک مستقیم فایل exe یا msi. فایل هر بار دانلود و اجرا می‌شود.";
                    break;
                case AppTypes.Command:
                    SourceLabel.Text = "دستور";
                    SourceBox.Tag = "DISM /Online /Enable-Feature /FeatureName:NetFx3 /All";
                    Hint.Text = "این دستور با cmd و دسترسی مدیر اجرا می‌شود.";
                    break;
                case AppTypes.Gpu:
                    Hint.Text = "کارت گرافیک خودکار تشخیص داده می‌شود. اگر فایل درایوری که اسمش nvidia، amd یا intel دارد در پوشه Installers\\Drivers باشد، همان نصب می‌شود. وگرنه برای Intel ابزار رسمی Intel نصب و برای NVIDIA و AMD صفحه دانلود رسمی باز می‌شود.";
                    if (string.IsNullOrWhiteSpace(NameBox.Text)) NameBox.Text = "درایور کارت گرافیک";
                    break;
            }
        }

        // ------------------------------------------------------------------ winget search

        async Task SearchAsync()
        {
            var q = (string.IsNullOrWhiteSpace(SourceBox.Text) ? NameBox.Text : SourceBox.Text)?.Trim();
            if (string.IsNullOrEmpty(q)) { SourceBox.Focus(); return; }

            ResultsPanel.Visibility = Visibility.Visible;
            ResultsList.ItemsSource = null;
            ResultsStatus.Visibility = Visibility.Visible;
            lastQuery = q;
            ResultsStatus.Text = $"در حال جستجوی «{q}»";
            SearchButton.IsEnabled = false;

            List<string[]> rows;
            try
            {
                rows = await Task.Run(() =>
                {
                    var eng = new InstallEngine();
                    eng.Run("winget", $"search \"{q.Replace("\"", "")}\" --source winget --accept-source-agreements", false, out var output);
                    return WingetTable.Parse(output);
                });
            }
            catch (Exception ex)
            {
                ResultsStatus.Text = "winget اجرا نشد: " + ex.Message;
                SearchButton.IsEnabled = true;
                return;
            }
            SearchButton.IsEnabled = true;
            ShowResults(rows.Select(r => new SearchResult { Name = r[0], Id = r[1], Version = r.Length > 2 ? r[2] : "" }).ToList(), q);
        }

        public void ShowResults(List<SearchResult> results, string q)
        {
            ResultsPanel.Visibility = Visibility.Visible;
            ResultsList.ItemsSource = results;
            ResultsStatus.Visibility = results.Count == 0 ? Visibility.Visible : Visibility.Collapsed;
            ResultsStatus.Text = $"نتیجه‌ای برای «{q}» پیدا نشد.";
        }

        void PickResult()
        {
            if (!(ResultsList.SelectedItem is SearchResult r)) return;
            SourceBox.Text = r.Id;
            if (string.IsNullOrWhiteSpace(NameBox.Text) || NameBox.Text.Trim().Equals(lastQuery, StringComparison.OrdinalIgnoreCase))
                NameBox.Text = r.Name;
            ResultsPanel.Visibility = Visibility.Collapsed;
        }

        string lastQuery;

        // ------------------------------------------------------------------ browse

        void Browse()
        {
            var d = new Microsoft.Win32.OpenFileDialog
            {
                Filter = "فایل نصبی|*.exe;*.msi;*.msix;*.msixbundle;*.appx;*.appxbundle;*.bat;*.cmd;*.ps1;*.reg|همه فایل‌ها|*.*"
            };
            if (Directory.Exists(ConfigStore.InstallersDir)) d.InitialDirectory = ConfigStore.InstallersDir;
            if (d.ShowDialog(this) != true) return;

            var path = d.FileName;
            var installers = Path.GetFullPath(ConfigStore.InstallersDir).TrimEnd('\\') + "\\";
            if (!path.StartsWith(installers, StringComparison.OrdinalIgnoreCase))
            {
                var ans = Dialog.Ask(this, "کپی در پوشه Installers؟",
                    "این فایل بیرون از پوشه Installers است. اگر کپی شود، روی ویندوز بعدی هم همراه Yorget در دسترس است.",
                    "کپی کن", "همین مسیر");
                if (ans == null) return;
                if (ans == true)
                {
                    try
                    {
                        Directory.CreateDirectory(installers);
                        var dest = Path.Combine(installers, Path.GetFileName(path));
                        File.Copy(path, dest, true);
                        path = dest;
                    }
                    catch (Exception ex) { Dialog.Info(this, "کپی انجام نشد", ex.Message); return; }
                }
            }
            var appDir = Path.GetFullPath(ConfigStore.AppDir).TrimEnd('\\') + "\\";
            SourceBox.Text = path.StartsWith(appDir, StringComparison.OrdinalIgnoreCase) ? path.Substring(appDir.Length) : path;
            if (string.IsNullOrWhiteSpace(NameBox.Text)) NameBox.Text = Path.GetFileNameWithoutExtension(path);
        }

        // ------------------------------------------------------------------ save

        void Accept()
        {
            var type = SelectedType;
            if (string.IsNullOrWhiteSpace(NameBox.Text)) { NameBox.Focus(); Flash(NameBox); return; }
            if (type != AppTypes.Gpu && string.IsNullOrWhiteSpace(SourceBox.Text)) { SourceBox.Focus(); Flash(SourceBox); return; }
            if (type == AppTypes.Url && !Uri.TryCreate(SourceBox.Text.Trim(), UriKind.Absolute, out _)) { SourceBox.Focus(); Flash(SourceBox); return; }

            entry.Name = NameBox.Text.Trim();
            entry.Category = ResolveCategory(CategoryBox.Text);
            entry.Type = type;
            entry.Source = type == AppTypes.Gpu ? null : SourceBox.Text.Trim();
            entry.Args = (type == AppTypes.Local || type == AppTypes.Url) && !string.IsNullOrWhiteSpace(ArgsBox.Text) ? ArgsBox.Text.Trim() : null;
            Result = entry;
            DialogResult = true;
        }

        static void Flash(Control c) => c.BorderBrush = Theme.B("Danger");
    }

    // ---------------------------------------------------------------------- dialogs

    /// <summary>Small confirm / info dialogs in the app's style (replaces MessageBox).</summary>
    public static class Dialog
    {
        public static bool Confirm(Window owner, string title, string message, string confirmText)
            => Show(owner, title, message, confirmText, "انصراف", null) == true;

        public static void Info(Window owner, string title, string message)
            => Show(owner, title, message, "باشه", null, null);

        /// <summary>Returns true (first), false (second) or null (cancel).</summary>
        public static bool? Ask(Window owner, string title, string message, string first, string second)
            => Show(owner, title, message, first, second, "انصراف");

        static bool? Show(Window owner, string title, string message, string primary, string secondary, string cancel)
        {
            bool? result = null;
            var w = new Window { Owner = owner, Width = 420, SizeToContent = SizeToContent.Height, ResizeMode = ResizeMode.NoResize, ShowInTaskbar = false, WindowStartupLocation = WindowStartupLocation.CenterOwner, Title = "Yorget" };
            Theme.Setup(w);

            var panel = new StackPanel { Margin = new Thickness(24, 22, 24, 20) };
            panel.Children.Add(new TextBlock { Text = title, Style = (Style)w.FindResource("T.Title"), Margin = new Thickness(0, 0, 0, 8) });
            panel.Children.Add(new TextBlock { Text = message, Style = (Style)w.FindResource("T.Body"), Foreground = Theme.B("Text2"), TextWrapping = TextWrapping.Wrap, LineHeight = 22 });

            var buttons = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right, Margin = new Thickness(0, 22, 0, 0) };
            Button Make(string text, string style, bool? value)
            {
                var b = new Button { Content = text, Style = (Style)w.FindResource(style), Height = 36, Margin = new Thickness(0, 0, 8, 0) };
                if (style != "Btn.Primary") b.Padding = new Thickness(16, 0, 16, 0);
                b.Click += (s, e) => { result = value; w.Close(); };
                return b;
            }
            if (cancel != null) { var c = Make(cancel, "Btn.Ghost", null); c.IsCancel = true; buttons.Children.Add(c); }
            if (secondary != null) { var s2 = Make(secondary, "Btn.Secondary", false); if (cancel == null) s2.IsCancel = true; buttons.Children.Add(s2); }
            var p = Make(primary, "Btn.Primary", true);
            p.Margin = new Thickness(0);
            p.IsDefault = true;
            buttons.Children.Add(p);
            panel.Children.Add(buttons);

            w.Content = panel;
            w.ShowDialog();
            return result;
        }
    }
}
