using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using System.Windows.Forms;

namespace Yorget
{
    public class MainForm : Form
    {
        YorgetConfig cfg;
        bool loading;
        bool running;
        InstallEngine engine;

        ListView list;
        TextBox log;
        ProgressBar progress;
        Label lblStatus, lblWinget, lblGpu;
        Button btnInstall, btnStop, btnAdd, btnEdit, btnRemove, btnUp, btnDown, btnAll, btnNone, btnFolder;

        public static readonly Font UiFont = new Font("Segoe UI", 9.5f);

        public MainForm()
        {
            Text = "Yorget — نصب خودکار برنامه‌ها";
            Font = UiFont;
            RightToLeft = RightToLeft.Yes;
            RightToLeftLayout = true;
            AutoScaleMode = AutoScaleMode.Dpi;
            StartPosition = FormStartPosition.CenterScreen;
            ClientSize = new Size(980, 700);
            MinimumSize = new Size(760, 520);
            try { Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath); } catch { }

            BuildUi();
            Load += async (s, e) => await OnLoadAsync();
            FormClosing += (s, e) =>
            {
                if (running && MessageBox.Show(this, "نصب در حال انجام است. خارج می‌شوید؟", "Yorget",
                        MessageBoxButtons.YesNo, MessageBoxIcon.Warning, MessageBoxDefaultButton.Button2, Rtl) != DialogResult.Yes)
                    e.Cancel = true;
            };
        }

        public const MessageBoxOptions Rtl = MessageBoxOptions.RtlReading | MessageBoxOptions.RightAlign;

        // ------------------------------------------------------------------ UI

        void BuildUi()
        {
            var header = new Panel { Dock = DockStyle.Top, Height = 78, BackColor = Color.FromArgb(24, 24, 27), Padding = new Padding(16, 10, 16, 8) };
            var title = new Label { Text = "Yorget", Font = new Font("Segoe UI Semibold", 18f), ForeColor = Color.White, AutoSize = true, Location = new Point(16, 8) };
            var sub = new Label { Text = "برنامه‌ها را یک بار انتخاب کنید؛ بعد از هر نصب ویندوز فقط «نصب» را بزنید.", ForeColor = Color.FromArgb(161, 161, 170), AutoSize = true, Location = new Point(18, 48) };
            lblWinget = new Label { ForeColor = Color.FromArgb(212, 212, 216), AutoSize = true, Anchor = AnchorStyles.Top | AnchorStyles.Right, Text = "winget: در حال بررسی ..." };
            lblGpu = new Label { ForeColor = Color.FromArgb(212, 212, 216), AutoSize = true, Anchor = AnchorStyles.Top | AnchorStyles.Right, Text = "کارت گرافیک: ..." };
            header.Controls.AddRange(new Control[] { title, sub, lblWinget, lblGpu });
            header.Resize += (s, e) =>
            {
                // RightToLeftLayout mirrors coordinates: x measured from right edge
                lblWinget.Location = new Point(header.Width - lblWinget.Width - 16, 14);
                lblGpu.Location = new Point(header.Width - lblGpu.Width - 16, 44);
            };

            var toolbar = new FlowLayoutPanel { Dock = DockStyle.Top, Height = 46, Padding = new Padding(10, 8, 10, 4), WrapContents = false, AutoScroll = false };
            btnAdd = Btn("افزودن برنامه", (s, e) => AddApp());
            btnEdit = Btn("ویرایش", (s, e) => EditSelected());
            btnRemove = Btn("حذف", (s, e) => RemoveSelected());
            btnUp = Btn("▲", (s, e) => MoveItem(-1), 40);
            btnDown = Btn("▼", (s, e) => MoveItem(+1), 40);
            btnAll = Btn("انتخاب همه", (s, e) => SetAllChecked(true));
            btnNone = Btn("هیچ‌کدام", (s, e) => SetAllChecked(false));
            btnFolder = Btn("پوشه Installers", (s, e) => OpenInstallers());
            toolbar.Controls.AddRange(new Control[] { btnAdd, btnEdit, btnRemove, btnUp, btnDown, Sep(), btnAll, btnNone, Sep(), btnFolder });

            list = new ListView
            {
                Dock = DockStyle.Fill,
                View = View.Details,
                CheckBoxes = true,
                FullRowSelect = true,
                HideSelection = false,
                MultiSelect = false,
                ShowItemToolTips = true,
                RightToLeftLayout = true,
                BorderStyle = BorderStyle.None
            };
            list.Columns.Add("برنامه", 330);
            list.Columns.Add("نوع", 100);
            list.Columns.Add("منبع", 300);
            list.Columns.Add("وضعیت", 150);
            list.ItemChecked += (s, e) => { if (!loading) { ((AppEntry)e.Item.Tag).Selected = e.Item.Checked; SaveQuiet(); UpdateCount(); } };
            list.DoubleClick += (s, e) => EditSelected();
            list.KeyDown += (s, e) => { if (e.KeyCode == Keys.Delete) RemoveSelected(); };

            log = new TextBox
            {
                Dock = DockStyle.Fill,
                Multiline = true,
                ReadOnly = true,
                ScrollBars = ScrollBars.Vertical,
                Font = new Font("Consolas", 9f),
                BackColor = Color.FromArgb(250, 250, 250),
                RightToLeft = RightToLeft.No,
                BorderStyle = BorderStyle.None
            };

            var split = new SplitContainer { Dock = DockStyle.Fill, Orientation = Orientation.Horizontal, SplitterWidth = 6 };
            split.Panel1.Controls.Add(list);
            split.Panel2.Controls.Add(log);

            var bottom = new Panel { Dock = DockStyle.Bottom, Height = 58, Padding = new Padding(12, 10, 12, 10) };
            btnInstall = new Button { Text = "نصب موارد انتخاب‌شده", Width = 190, Height = 36, Dock = DockStyle.Left, BackColor = Color.FromArgb(24, 24, 27), ForeColor = Color.White, FlatStyle = FlatStyle.Flat, Font = new Font("Segoe UI Semibold", 10f) };
            btnInstall.FlatAppearance.BorderSize = 0;
            btnInstall.Click += async (s, e) => await InstallSelectedAsync();
            btnStop = new Button { Text = "توقف", Width = 80, Height = 36, Dock = DockStyle.Left, Enabled = false, FlatStyle = FlatStyle.System };
            btnStop.Click += (s, e) => { if (engine != null) { engine.Cancel = true; btnStop.Enabled = false; AppendLog("بعد از اتمام مورد فعلی متوقف می‌شود ..."); } };
            var gap = new Panel { Width = 8, Dock = DockStyle.Left };
            progress = new ProgressBar { Dock = DockStyle.Right, Width = 260, Height = 20 };
            lblStatus = new Label { Dock = DockStyle.Fill, TextAlign = ContentAlignment.MiddleRight, Padding = new Padding(12, 0, 12, 0) };
            bottom.Controls.Add(lblStatus);
            bottom.Controls.Add(progress);
            bottom.Controls.Add(btnStop);
            bottom.Controls.Add(gap);
            bottom.Controls.Add(btnInstall);

            Controls.Add(split);
            Controls.Add(bottom);
            Controls.Add(toolbar);
            Controls.Add(header);

            Shown += (s, e) => { try { split.SplitterDistance = (int)(split.Height * 0.66); } catch { } };
        }

        static Button Btn(string text, EventHandler click, int width = 0)
        {
            var b = new Button { Text = text, AutoSize = width == 0, Width = width == 0 ? 80 : width, Height = 30, FlatStyle = FlatStyle.System, Margin = new Padding(3, 0, 3, 0) };
            b.Click += click;
            return b;
        }

        static Control Sep() => new Label { Width = 1, Height = 26, BackColor = Color.Gainsboro, Margin = new Padding(8, 2, 8, 0) };

        // ------------------------------------------------------------------ load

        async Task OnLoadAsync()
        {
            ConfigStore.EnsureFolders();
            try { cfg = ConfigStore.Load(); }
            catch (Exception ex)
            {
                MessageBox.Show(this, "فایل yorget.json خراب است و لیست پیش‌فرض بارگذاری شد.\n\n" + ex.Message, "Yorget", MessageBoxButtons.OK, MessageBoxIcon.Warning, MessageBoxDefaultButton.Button1, Rtl);
                try { File.Copy(ConfigStore.ConfigPath, ConfigStore.ConfigPath + ".bak", true); } catch { }
                cfg = ConfigStore.Defaults();
                SaveQuiet();
            }
            FillList();
            AppendLog("لیست از این فایل خوانده شد: " + ConfigStore.ConfigPath);

            var eng = new InstallEngine();
            var wv = await Task.Run(() => eng.WingetVersion());
            lblWinget.Text = wv != null ? "winget: " + wv + "  ✔" : "winget: پیدا نشد (هنگام نصب تلاش برای فعال‌سازی)";
            var gpus = await Task.Run(() => Gpu.Detect());
            lblGpu.Text = "کارت گرافیک: " + (gpus.Count == 0 ? "نامشخص" : string.Join(" + ", gpus.Select(g => g.Name)));
            OnResizeHeader();
        }

        void OnResizeHeader()
        {
            var h = lblWinget.Parent;
            lblWinget.Location = new Point(h.Width - lblWinget.Width - 16, 14);
            lblGpu.Location = new Point(h.Width - lblGpu.Width - 16, 44);
        }

        void FillList(AppEntry select = null)
        {
            loading = true;
            list.BeginUpdate();
            list.Items.Clear();
            list.Groups.Clear();

            // order: by category (stable order of first appearance after sorting names)
            var cats = cfg.Apps.Select(a => a.Category ?? "سایر").Distinct().OrderBy(c => c, StringComparer.CurrentCulture).ToList();
            var groups = cats.ToDictionary(c => c, c => new ListViewGroup(c, c));
            foreach (var g in groups.Values) list.Groups.Add(g);

            foreach (var a in cfg.Apps)
            {
                var it = new ListViewItem(a.Name) { Tag = a, Checked = a.Selected, Group = groups[a.Category ?? "سایر"] };
                it.SubItems.Add(AppTypes.Display(a.Type));
                it.SubItems.Add(a.Type == AppTypes.Gpu ? "تشخیص خودکار" : a.Source ?? "");
                it.SubItems.Add("");
                it.ToolTipText = a.Source;
                if (a.Type == AppTypes.Local && !File.Exists(InstallEngine.ResolvePath(a.Source)))
                {
                    it.SubItems[3].Text = "فایل موجود نیست";
                    it.ForeColor = Color.FromArgb(180, 83, 9);
                }
                list.Items.Add(it);
                if (a == select) { it.Selected = true; it.EnsureVisible(); }
            }
            list.EndUpdate();
            loading = false;
            UpdateCount();
        }

        void UpdateCount()
        {
            if (running) return;
            lblStatus.Text = $"{cfg.Apps.Count(a => a.Selected)} مورد از {cfg.Apps.Count} انتخاب شده";
        }

        void SaveQuiet()
        {
            try { ConfigStore.Save(cfg); }
            catch (Exception ex) { AppendLog("ذخیره لیست ناموفق بود: " + ex.Message); }
        }

        // ------------------------------------------------------------------ editing

        AppEntry Current => list.SelectedItems.Count > 0 ? (AppEntry)list.SelectedItems[0].Tag : null;

        IEnumerable<string> Categories => cfg.Apps.Select(a => a.Category).Where(c => !string.IsNullOrWhiteSpace(c)).Distinct().OrderBy(c => c);

        void AddApp()
        {
            if (running) return;
            var e = new AppEntry { Type = AppTypes.Winget, Selected = true, Category = Current?.Category ?? Categories.LastOrDefault() };
            using (var f = new EditForm(e, Categories, true))
            {
                if (f.ShowDialog(this) != DialogResult.OK) return;
                cfg.Apps.Add(f.Result);
                SaveQuiet();
                FillList(f.Result);
            }
        }

        void EditSelected()
        {
            if (running) return;
            var cur = Current;
            if (cur == null) return;
            using (var f = new EditForm(cur.Clone(), Categories, false))
            {
                if (f.ShowDialog(this) != DialogResult.OK) return;
                var i = cfg.Apps.IndexOf(cur);
                cfg.Apps[i] = f.Result;
                SaveQuiet();
                FillList(f.Result);
            }
        }

        void RemoveSelected()
        {
            if (running) return;
            var cur = Current;
            if (cur == null) return;
            if (MessageBox.Show(this, $"«{cur.Name}» از لیست حذف شود؟", "Yorget", MessageBoxButtons.YesNo, MessageBoxIcon.Question, MessageBoxDefaultButton.Button2, Rtl) != DialogResult.Yes) return;
            cfg.Apps.Remove(cur);
            SaveQuiet();
            FillList();
        }

        void MoveItem(int dir)
        {
            if (running) return;
            var cur = Current;
            if (cur == null) return;
            // move within the same category
            var same = cfg.Apps.Where(a => a.Category == cur.Category).ToList();
            int k = same.IndexOf(cur) + dir;
            if (k < 0 || k >= same.Count) return;
            var other = same[k];
            int i = cfg.Apps.IndexOf(cur), j = cfg.Apps.IndexOf(other);
            cfg.Apps[i] = other; cfg.Apps[j] = cur;
            SaveQuiet();
            FillList(cur);
        }

        void SetAllChecked(bool v)
        {
            if (running) return;
            foreach (var a in cfg.Apps) a.Selected = v;
            SaveQuiet();
            FillList();
        }

        void OpenInstallers()
        {
            ConfigStore.EnsureFolders();
            try { Process.Start("explorer.exe", "\"" + ConfigStore.InstallersDir + "\""); } catch { }
        }

        // ------------------------------------------------------------------ install

        void AppendLog(string s)
        {
            if (InvokeRequired) { BeginInvoke(new Action<string>(AppendLog), s); return; }
            log.AppendText($"[{DateTime.Now:HH:mm:ss}] {s}{Environment.NewLine}");
        }

        void SetRunning(bool r)
        {
            running = r;
            btnInstall.Enabled = !r;
            btnStop.Enabled = r;
            foreach (var b in new[] { btnAdd, btnEdit, btnRemove, btnUp, btnDown, btnAll, btnNone }) b.Enabled = !r;
            list.Enabled = true;
        }

        async Task InstallSelectedAsync()
        {
            // install order: order of categories as shown, then list order
            var items = list.Items.Cast<ListViewItem>().Where(i => i.Checked).ToList();
            if (items.Count == 0)
            {
                MessageBox.Show(this, "هیچ برنامه‌ای انتخاب نشده است.", "Yorget", MessageBoxButtons.OK, MessageBoxIcon.Information, MessageBoxDefaultButton.Button1, Rtl);
                return;
            }
            var ordered = list.Groups.Cast<ListViewGroup>()
                .SelectMany(g => items.Where(i => i.Group == g))
                .ToList();

            foreach (var it in ordered) { it.SubItems[3].Text = "در صف"; it.ForeColor = SystemColors.WindowText; }

            engine = new InstallEngine();
            engine.Log += AppendLog;
            SetRunning(true);
            progress.Minimum = 0; progress.Maximum = ordered.Count; progress.Value = 0;

            var counts = new Dictionary<InstallResult, int>();
            bool needsWinget = ordered.Any(i => ((AppEntry)i.Tag).Type == AppTypes.Winget || ((AppEntry)i.Tag).Type == AppTypes.Gpu);
            AppendLog("———— شروع نصب ————");
            bool wingetOk = !needsWinget || await Task.Run(() => engine.EnsureWinget());
            if (needsWinget)
                lblWinget.Text = wingetOk ? "winget: " + (await Task.Run(() => engine.WingetVersion())) + "  ✔" : "winget: در دسترس نیست ✖";
            OnResizeHeader();

            int n = 0;
            foreach (var it in ordered)
            {
                if (engine.Cancel) { it.SubItems[3].Text = "لغو شد"; continue; }
                var a = (AppEntry)it.Tag;
                n++;
                lblStatus.Text = $"({n}/{ordered.Count}) در حال نصب: {a.Name}";
                it.SubItems[3].Text = "در حال نصب ...";
                it.EnsureVisible();
                AppendLog($"[{n}/{ordered.Count}] {a.Name}");

                InstallResult r;
                if (a.Type == AppTypes.Winget && !wingetOk)
                {
                    AppendLog("    رد شد: winget در دسترس نیست.");
                    r = InstallResult.Failed;
                }
                else
                {
                    try { r = await Task.Run(() => engine.Install(a)); }
                    catch (Exception ex) { AppendLog("    " + ex.Message); r = InstallResult.Failed; }
                }

                counts[r] = counts.TryGetValue(r, out var c) ? c + 1 : 1;
                ShowResult(it, r);
                progress.Value = Math.Min(progress.Maximum, progress.Value + 1);
            }

            SetRunning(false);
            int ok = Get(counts, InstallResult.Success) + Get(counts, InstallResult.RebootRequired);
            var summary = $"نصب شد: {ok}   از قبل نصب بود: {Get(counts, InstallResult.AlreadyInstalled)}   نیاز به اقدام دستی: {Get(counts, InstallResult.ManualAction)}   خطا: {Get(counts, InstallResult.Failed)}";
            lblStatus.Text = summary;
            AppendLog("———— پایان ————  " + summary);

            var msg = summary.Replace("   ", "\n");
            if (Get(counts, InstallResult.RebootRequired) > 0) msg += "\n\nبرای کامل شدن نصب بعضی برنامه‌ها، ویندوز را ری‌استارت کنید.";
            if (Get(counts, InstallResult.Failed) > 0) msg += "\n\nجزئیات خطاها در بخش گزارش (پایین پنجره) آمده است.";
            MessageBox.Show(this, msg, "Yorget", MessageBoxButtons.OK,
                Get(counts, InstallResult.Failed) > 0 ? MessageBoxIcon.Warning : MessageBoxIcon.Information, MessageBoxDefaultButton.Button1, Rtl);
            engine = null;
        }

        static int Get(Dictionary<InstallResult, int> d, InstallResult r) => d.TryGetValue(r, out var v) ? v : 0;

        static void ShowResult(ListViewItem it, InstallResult r)
        {
            string t; Color c;
            switch (r)
            {
                case InstallResult.Success: t = "✔ نصب شد"; c = Color.FromArgb(21, 128, 61); break;
                case InstallResult.AlreadyInstalled: t = "✔ از قبل نصب بود"; c = Color.FromArgb(82, 82, 91); break;
                case InstallResult.RebootRequired: t = "✔ نیاز به ری‌استارت"; c = Color.FromArgb(21, 128, 61); break;
                case InstallResult.ManualAction: t = "⚠ اقدام دستی"; c = Color.FromArgb(180, 83, 9); break;
                case InstallResult.Skipped: t = "لغو شد"; c = Color.Gray; break;
                default: t = "✖ خطا"; c = Color.FromArgb(185, 28, 28); break;
            }
            it.SubItems[3].Text = t;
            it.ForeColor = c;
        }
    }
}
