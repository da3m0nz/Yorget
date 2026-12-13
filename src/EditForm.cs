using System;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using System.Windows.Forms;

namespace Yorget
{
    public class EditForm : Form
    {
        public AppEntry Result { get; private set; }
        readonly AppEntry entry;

        TextBox txtName, txtSource, txtArgs;
        ComboBox cmbCategory, cmbType;
        Button btnBrowse, btnSearch;
        Label lblSource, lblHint;

        static readonly string[] TypeNames = { "winget (نصب آنلاین)", "فایل نصبی (روی فلش/سیستم)", "لینک دانلود مستقیم", "دستور (cmd)", "درایور کارت گرافیک (خودکار)" };

        public EditForm(AppEntry e, IEnumerable<string> categories, bool isNew)
        {
            entry = e;
            Text = isNew ? "افزودن برنامه" : "ویرایش برنامه";
            Font = MainForm.UiFont;
            RightToLeft = RightToLeft.Yes;
            RightToLeftLayout = true;
            AutoScaleMode = AutoScaleMode.Dpi;
            FormBorderStyle = FormBorderStyle.FixedDialog;
            MaximizeBox = MinimizeBox = false;
            ShowInTaskbar = false;
            StartPosition = FormStartPosition.CenterParent;
            ClientSize = new Size(620, 330);

            var t = new TableLayoutPanel { Dock = DockStyle.Fill, ColumnCount = 3, Padding = new Padding(14), RowCount = 7 };
            t.ColumnStyles.Add(new ColumnStyle(SizeType.Absolute, 120));
            t.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 100));
            t.ColumnStyles.Add(new ColumnStyle(SizeType.Absolute, 130));

            txtName = new TextBox { Dock = DockStyle.Fill, Text = e.Name };
            cmbCategory = new ComboBox { Dock = DockStyle.Fill, DropDownStyle = ComboBoxStyle.DropDown, Text = e.Category };
            cmbCategory.Items.AddRange(categories.Cast<object>().ToArray());
            cmbType = new ComboBox { Dock = DockStyle.Fill, DropDownStyle = ComboBoxStyle.DropDownList };
            cmbType.Items.AddRange(TypeNames);
            txtSource = new TextBox { Dock = DockStyle.Fill, Text = e.Source, RightToLeft = RightToLeft.No };
            txtArgs = new TextBox { Dock = DockStyle.Fill, Text = e.Args, RightToLeft = RightToLeft.No };
            btnBrowse = new Button { Text = "انتخاب فایل ...", Dock = DockStyle.Fill, FlatStyle = FlatStyle.System };
            btnSearch = new Button { Text = "جستجو در winget", Dock = DockStyle.Fill, FlatStyle = FlatStyle.System };
            btnBrowse.Click += (s, ev) => Browse();
            btnSearch.Click += (s, ev) => Search();
            lblSource = L("منبع:");
            lblHint = new Label { Dock = DockStyle.Fill, ForeColor = Color.DimGray, AutoSize = false };

            t.Controls.Add(L("نام برنامه:"), 0, 0); t.Controls.Add(txtName, 1, 0); t.SetColumnSpan(txtName, 2);
            t.Controls.Add(L("دسته:"), 0, 1); t.Controls.Add(cmbCategory, 1, 1); t.SetColumnSpan(cmbCategory, 2);
            t.Controls.Add(L("نوع نصب:"), 0, 2); t.Controls.Add(cmbType, 1, 2); t.SetColumnSpan(cmbType, 2);
            t.Controls.Add(lblSource, 0, 3); t.Controls.Add(txtSource, 1, 3);
            var srcButtons = new Panel { Dock = DockStyle.Fill, Margin = Padding.Empty };
            srcButtons.Controls.Add(btnBrowse); srcButtons.Controls.Add(btnSearch);
            t.Controls.Add(srcButtons, 2, 3);
            t.Controls.Add(L("پارامتر نصب:"), 0, 4); t.Controls.Add(txtArgs, 1, 4); t.SetColumnSpan(txtArgs, 2);
            t.Controls.Add(lblHint, 0, 5); t.SetColumnSpan(lblHint, 3);
            for (int i = 0; i < 5; i++) t.RowStyles.Add(new RowStyle(SizeType.Absolute, 36));
            t.RowStyles.Add(new RowStyle(SizeType.Percent, 100));
            t.RowStyles.Add(new RowStyle(SizeType.Absolute, 44));

            var ok = new Button { Text = "ذخیره", DialogResult = DialogResult.None, Width = 100, Height = 32, FlatStyle = FlatStyle.System };
            var cancel = new Button { Text = "انصراف", DialogResult = DialogResult.Cancel, Width = 100, Height = 32, FlatStyle = FlatStyle.System };
            ok.Click += (s, ev) => Accept();
            var btns = new FlowLayoutPanel { Dock = DockStyle.Fill, FlowDirection = FlowDirection.LeftToRight };
            btns.Controls.Add(ok); btns.Controls.Add(cancel);
            t.Controls.Add(btns, 0, 6); t.SetColumnSpan(btns, 3);

            Controls.Add(t);
            AcceptButton = ok;
            CancelButton = cancel;

            cmbType.SelectedIndexChanged += (s, ev) => UpdateType();
            var idx = Array.IndexOf(AppTypes.All, e.Type);
            cmbType.SelectedIndex = idx < 0 ? 0 : idx;
            UpdateType();
        }

        static Label L(string s) => new Label { Text = s, Dock = DockStyle.Fill, TextAlign = ContentAlignment.MiddleLeft };

        string SelectedType => AppTypes.All[Math.Max(0, cmbType.SelectedIndex)];

        void UpdateType()
        {
            var type = SelectedType;
            btnBrowse.Visible = type == AppTypes.Local;
            btnSearch.Visible = type == AppTypes.Winget;
            txtSource.Enabled = type != AppTypes.Gpu;
            txtArgs.Enabled = type != AppTypes.Gpu && type != AppTypes.Command;
            switch (type)
            {
                case AppTypes.Winget:
                    lblSource.Text = "شناسه winget:";
                    lblHint.Text = "شناسه دقیق بسته در winget، مثل Google.Chrome. برای نصب چند بسته با هم، شناسه‌ها را با فاصله جدا کنید.\n" +
                                   "پارامتر نصب معمولاً خالی می‌ماند (Yorget خودش نصب بی‌صدا را درخواست می‌کند).";
                    break;
                case AppTypes.Local:
                    lblSource.Text = "مسیر فایل:";
                    lblHint.Text = "فایل نصبی را در پوشه Installers کنار Yorget بگذارید تا روی فلش همراهتان باشد؛ مثل Installers\\NetMod.exe\n" +
                                   "پارامتر نصب بی‌صدا (اختیاری): معمولاً /S یا /silent یا /quiet. خالی بگذارید تا نصب‌کننده عادی باز شود.";
                    break;
                case AppTypes.Url:
                    lblSource.Text = "لینک دانلود:";
                    lblHint.Text = "لینک مستقیم فایل نصبی (exe یا msi). فایل دانلود و اجرا می‌شود.\nپارامتر نصب بی‌صدا (اختیاری): /S یا /silent یا /quiet.";
                    break;
                case AppTypes.Command:
                    lblSource.Text = "دستور:";
                    lblHint.Text = "یک دستور که با cmd اجرا می‌شود. مثال:\nDISM /Online /Enable-Feature /FeatureName:NetFx3 /All /NoRestart";
                    break;
                case AppTypes.Gpu:
                    lblSource.Text = "منبع:";
                    lblHint.Text = "کارت گرافیک خودکار تشخیص داده می‌شود. اگر فایل درایور (با nvidia / amd / intel در اسمش) در Installers\\Drivers باشد، همان نصب می‌شود.\n" +
                                   "وگرنه برای Intel ابزار رسمی Intel نصب می‌شود و برای NVIDIA/AMD صفحه دانلود رسمی باز می‌شود.";
                    break;
            }
        }

        void Browse()
        {
            using (var d = new OpenFileDialog { Filter = "فایل نصبی|*.exe;*.msi;*.msix;*.msixbundle;*.appx;*.appxbundle;*.bat;*.cmd;*.ps1;*.reg|همه فایل‌ها|*.*" })
            {
                if (Directory.Exists(ConfigStore.InstallersDir)) d.InitialDirectory = ConfigStore.InstallersDir;
                if (d.ShowDialog(this) != DialogResult.OK) return;

                var path = d.FileName;
                var installers = Path.GetFullPath(ConfigStore.InstallersDir).TrimEnd('\\') + "\\";
                if (!path.StartsWith(installers, StringComparison.OrdinalIgnoreCase))
                {
                    var ans = MessageBox.Show(this,
                        "این فایل بیرون از پوشه Installers است.\nبرای اینکه دفعه بعد (روی ویندوز جدید) هم پیدا شود، در پوشه Installers کپی شود؟",
                        "Yorget", MessageBoxButtons.YesNoCancel, MessageBoxIcon.Question, MessageBoxDefaultButton.Button1, MainForm.Rtl);
                    if (ans == DialogResult.Cancel) return;
                    if (ans == DialogResult.Yes)
                    {
                        try
                        {
                            Directory.CreateDirectory(installers);
                            var dest = Path.Combine(installers, Path.GetFileName(path));
                            File.Copy(path, dest, true);
                            path = dest;
                        }
                        catch (Exception ex)
                        {
                            MessageBox.Show(this, "کپی ناموفق بود: " + ex.Message, "Yorget", MessageBoxButtons.OK, MessageBoxIcon.Error, MessageBoxDefaultButton.Button1, MainForm.Rtl);
                            return;
                        }
                    }
                }

                // store relative to Yorget's folder when possible, so it works from any drive letter
                var appDir = Path.GetFullPath(ConfigStore.AppDir).TrimEnd('\\') + "\\";
                txtSource.Text = path.StartsWith(appDir, StringComparison.OrdinalIgnoreCase) ? path.Substring(appDir.Length) : path;
                if (string.IsNullOrWhiteSpace(txtName.Text)) txtName.Text = Path.GetFileNameWithoutExtension(path);
            }
        }

        void Search()
        {
            using (var f = new SearchForm(string.IsNullOrWhiteSpace(txtName.Text) ? txtSource.Text : txtName.Text))
            {
                if (f.ShowDialog(this) != DialogResult.OK || f.PickedId == null) return;
                var cur = txtSource.Text.Trim();
                txtSource.Text = string.IsNullOrEmpty(cur) || ModifierKeys != Keys.Shift ? f.PickedId : cur + " " + f.PickedId;
                if (string.IsNullOrWhiteSpace(txtName.Text)) txtName.Text = f.PickedName;
            }
        }

        void Accept()
        {
            var type = SelectedType;
            if (string.IsNullOrWhiteSpace(txtName.Text)) { Warn("نام برنامه را وارد کنید."); return; }
            if (type != AppTypes.Gpu && string.IsNullOrWhiteSpace(txtSource.Text)) { Warn(lblSource.Text.TrimEnd(':') + " را وارد کنید."); return; }
            if (type == AppTypes.Url && !Uri.TryCreate(txtSource.Text.Trim(), UriKind.Absolute, out _)) { Warn("لینک معتبر نیست."); return; }

            entry.Name = txtName.Text.Trim();
            entry.Category = string.IsNullOrWhiteSpace(cmbCategory.Text) ? "سایر" : cmbCategory.Text.Trim();
            entry.Type = type;
            entry.Source = type == AppTypes.Gpu ? null : txtSource.Text.Trim();
            entry.Args = string.IsNullOrWhiteSpace(txtArgs.Text) || !txtArgs.Enabled ? null : txtArgs.Text.Trim();
            Result = entry;
            DialogResult = DialogResult.OK;
        }

        void Warn(string s) => MessageBox.Show(this, s, "Yorget", MessageBoxButtons.OK, MessageBoxIcon.Warning, MessageBoxDefaultButton.Button1, MainForm.Rtl);
    }

    /// <summary>Runs "winget search" and lets the user pick a package.</summary>
    public class SearchForm : Form
    {
        public string PickedId { get; private set; }
        public string PickedName { get; private set; }

        TextBox txt;
        ListView results;
        Label status;
        Button go;

        public SearchForm(string query)
        {
            Text = "جستجو در winget";
            Font = MainForm.UiFont;
            RightToLeft = RightToLeft.Yes;
            RightToLeftLayout = true;
            AutoScaleMode = AutoScaleMode.Dpi;
            StartPosition = FormStartPosition.CenterParent;
            ShowInTaskbar = false;
            MinimizeBox = false;
            ClientSize = new Size(640, 440);

            var top = new TableLayoutPanel { Dock = DockStyle.Top, Height = 46, ColumnCount = 2, Padding = new Padding(10, 8, 10, 4) };
            top.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 100));
            top.ColumnStyles.Add(new ColumnStyle(SizeType.Absolute, 100));
            txt = new TextBox { Dock = DockStyle.Fill, Text = query, RightToLeft = RightToLeft.No };
            go = new Button { Text = "جستجو", Dock = DockStyle.Fill, FlatStyle = FlatStyle.System };
            go.Click += async (s, e) => await DoSearch();
            top.Controls.Add(txt, 0, 0); top.Controls.Add(go, 1, 0);

            results = new ListView { Dock = DockStyle.Fill, View = View.Details, FullRowSelect = true, MultiSelect = false, RightToLeft = RightToLeft.No, HideSelection = false };
            results.Columns.Add("Name", 250); results.Columns.Add("Id", 240); results.Columns.Add("Version", 110);
            results.DoubleClick += (s, e) => Pick();

            var bottom = new FlowLayoutPanel { Dock = DockStyle.Bottom, Height = 46, Padding = new Padding(8) };
            var ok = new Button { Text = "انتخاب", Width = 100, Height = 30, FlatStyle = FlatStyle.System };
            ok.Click += (s, e) => Pick();
            var cancel = new Button { Text = "انصراف", Width = 100, Height = 30, DialogResult = DialogResult.Cancel, FlatStyle = FlatStyle.System };
            status = new Label { AutoSize = true, Padding = new Padding(10, 8, 0, 0), ForeColor = Color.DimGray, Text = "Shift + انتخاب: اضافه کردن به شناسه‌های قبلی" };
            bottom.Controls.AddRange(new Control[] { ok, cancel, status });

            Controls.Add(results); Controls.Add(bottom); Controls.Add(top);
            AcceptButton = go; CancelButton = cancel;
            Shown += async (s, e) => { if (!string.IsNullOrWhiteSpace(txt.Text)) await DoSearch(); };
        }

        void Pick()
        {
            if (results.SelectedItems.Count == 0) return;
            PickedName = results.SelectedItems[0].Text;
            PickedId = results.SelectedItems[0].SubItems[1].Text;
            DialogResult = DialogResult.OK;
        }

        async Task DoSearch()
        {
            var q = txt.Text.Trim();
            if (q.Length == 0) return;
            go.Enabled = false;
            status.Text = "در حال جستجو ...";
            results.Items.Clear();
            string output = null; int code = -1;
            try
            {
                await Task.Run(() =>
                {
                    var eng = new InstallEngine();
                    code = eng.Run("winget", $"search \"{q.Replace("\"", "")}\" --source winget --accept-source-agreements", false, out output);
                });
            }
            catch (Exception ex) { status.Text = "winget اجرا نشد: " + ex.Message; go.Enabled = true; return; }

            var rows = WingetTable.Parse(output);
            foreach (var r in rows)
            {
                var it = new ListViewItem(r[0]);
                it.SubItems.Add(r.Length > 1 ? r[1] : "");
                it.SubItems.Add(r.Length > 2 ? r[2] : "");
                results.Items.Add(it);
            }
            status.Text = rows.Count == 0 ? "نتیجه‌ای پیدا نشد." : $"{rows.Count} نتیجه — روی مورد دلخواه دوبار کلیک کنید.";
            if (rows.Count > 0) { results.Items[0].Selected = true; results.Focus(); AcceptButton = null; }
            go.Enabled = true;
        }
    }

    /// <summary>Parses winget's fixed-width tables (Name / Id / Version / ...).</summary>
    public static class WingetTable
    {
        public static List<string[]> Parse(string output)
        {
            var rows = new List<string[]>();
            if (string.IsNullOrEmpty(output)) return rows;
            var lines = output.Replace("\r\n", "\n").Split('\n').Select(InstallEngine.Clean).ToList();
            int sep = lines.FindIndex(l => l.Length > 10 && l.Trim().All(c => c == '-'));
            if (sep < 1) return rows;
            var header = lines[sep - 1];

            // column starts = positions where a word starts after 1+ spaces
            var starts = new List<int>();
            for (int i = 0; i < header.Length; i++)
                if (header[i] != ' ' && (i == 0 || header[i - 1] == ' ')) starts.Add(i);
            if (starts.Count < 2) return rows;

            for (int k = sep + 1; k < lines.Count; k++)
            {
                var l = lines[k];
                if (string.IsNullOrWhiteSpace(l)) continue;
                var cells = new string[starts.Count];
                for (int c = 0; c < starts.Count; c++)
                {
                    int a = starts[c];
                    int b = c + 1 < starts.Count ? starts[c + 1] : l.Length;
                    cells[c] = a < l.Length ? l.Substring(a, Math.Min(b, l.Length) - a).Trim() : "";
                }
                if (cells[1].Length == 0 || cells[1].Contains(" ")) continue;
                rows.Add(cells);
            }
            return rows;
        }
    }
}
