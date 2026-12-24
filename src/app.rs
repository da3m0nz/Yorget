//! The Yorget window: state, messages, update and view.
//!
//! The UI is right-to-left. iced lays rows out left-to-right, so rows are built
//! in reading order and reversed with [`rtl`].

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use iced::widget::{button, column, container, image, mouse_area, opaque, row, scrollable, space, stack, text, text_input, Column, Row};
use iced::{window, Alignment, Color, Element, Length, Padding, Subscription, Task};

use crate::config::{self, AppEntry, AppType, Config};
use crate::fa;
use crate::icons::{icon, Icon};
use crate::installer::{self, Engine, Outcome};
use crate::theme::{self as th, Palette, MEDIUM, MONO, SEMIBOLD};

// ====================================================================== state

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Muted,
    Running,
    Success,
    Warning,
    Danger,
}

#[derive(Debug, Clone, Default)]
pub struct RowStatus {
    pub text: String,
    pub tone: Option<Tone>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Name,
    Source,
}

#[derive(Debug, Clone)]
pub struct EditState {
    index: Option<usize>,
    name: String,
    kind: AppType,
    source: String,
    args: String,
    category: String,
    selected: bool,
    results: Option<Vec<(String, String, String)>>,
    results_note: String,
    searching: bool,
    last_query: String,
    picked: Option<usize>,
    invalid: Option<Field>,
    note: String,
}

#[derive(Debug, Clone)]
pub enum Confirm {
    Delete(usize),
    Exit,
}

#[derive(Debug, Clone)]
pub enum Modal {
    Edit(Box<EditState>),
    Confirm { title: String, message: String, action_label: String, action: Confirm },
    Info { title: String, message: String },
}

pub struct Shot {
    pub dir: PathBuf,
    pub step: usize,
}

pub struct App {
    p: Palette,
    cfg: Config,
    demo: bool,
    category: Option<String>,
    search: String,
    status: Vec<RowStatus>,
    hovered: Option<usize>,
    winget: Option<Option<String>>,
    gpu: String,
    running: bool,
    cancel: Arc<AtomicBool>,
    progress: (usize, usize),
    footer: Option<(String, String)>,
    summary: Option<String>,
    log: Vec<String>,
    show_log: bool,
    modal: Option<Modal>,
    pub shot: Option<Shot>,
}

// ====================================================================== messages

#[derive(Debug, Clone)]
pub enum InstallEvent {
    Log(String),
    Winget(Option<String>),
    Start(usize),
    Done(usize, Outcome),
    Finished,
}

#[derive(Debug, Clone)]
pub enum Message {
    System(Option<String>, String),
    Nav(Option<String>),
    Search(String),
    Toggle(usize),
    Hover(Option<usize>),
    SelectVisible(bool),
    Add,
    Edit(usize),
    AskDelete(usize),
    ConfirmYes,
    CloseModal,
    OpenFolder,
    ToggleLog,
    Install,
    Stop,
    Installer(InstallEvent),
    CloseRequested(window::Id),
    // edit modal
    EName(String),
    EKind(AppType),
    ESource(String),
    EArgs(String),
    ECategory(String),
    ESearch,
    EResults(String, Result<Vec<(String, String, String)>, String>),
    EPick(usize),
    EBrowse,
    EBrowsed(Option<PathBuf>),
    ESave,
    // screenshots
    ShotCapture,
    ShotTaken(window::Screenshot),
}

// ====================================================================== boot

impl App {
    pub fn new(dark: bool) -> (Self, Task<Message>) {
        config::ensure_folders();
        let mut modal = None;
        let cfg = match config::load() {
            Ok(c) => c,
            Err(e) => {
                let _ = std::fs::copy(config::config_path(), config::config_path().with_extension("json.bak"));
                let c = config::defaults();
                let _ = config::save(&c);
                modal = Some(Modal::Info {
                    title: "لیست قبلی خوانده نشد".into(),
                    message: format!("فایل yorget.json خراب بود. یک نسخه پشتیبان با پسوند bak ساخته شد و لیست پیش‌فرض بارگذاری شد.\n\n{e}"),
                });
                c
            }
        };
        let mut cfg = cfg;
        let added = config::add_new_defaults(&mut cfg);
        if added > 0 {
            let _ = config::save(&cfg);
        }
        let mut app = Self::with(cfg, dark, false);
        app.modal = modal;
        app.push_log(format!("لیست از این فایل خوانده شد: {}", config::config_path().display()));
        if added > 0 {
            app.push_log(format!("{} برنامه تازه به لیست پیش‌فرض اضافه شد (بدون تیک).", fa::num(added)));
        }
        let detect = Task::perform(
            async {
                tokio::task::spawn_blocking(|| {
                    let w = installer::winget_version();
                    let g = crate::gpu::detect();
                    let gpu = if g.is_empty() { "کارت گرافیک نامشخص".to_string() } else { g.iter().map(|g| g.name.clone()).collect::<Vec<_>>().join(" + ") };
                    (w, gpu)
                })
                .await
                .unwrap_or((None, "کارت گرافیک نامشخص".into()))
            },
            |(w, g)| Message::System(w, g),
        );
        (app, detect)
    }

    pub fn with(cfg: Config, dark: bool, demo: bool) -> Self {
        let mut app = Self {
            p: if dark { Palette::dark() } else { Palette::light() },
            status: Vec::new(),
            cfg,
            demo,
            category: None,
            search: String::new(),
            hovered: None,
            winget: None,
            gpu: "کارت گرافیک".into(),
            running: false,
            cancel: Arc::new(AtomicBool::new(false)),
            progress: (0, 0),
            footer: None,
            summary: None,
            log: Vec::new(),
            show_log: false,
            modal: None,
            shot: None,
        };
        app.reset_status();
        app
    }

    pub fn theme(&self) -> iced::Theme {
        self.p.iced_theme()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        window::close_requests().map(Message::CloseRequested)
    }

    // ------------------------------------------------------------------ helpers

    fn save(&mut self) {
        if self.demo {
            return;
        }
        if let Err(e) = config::save(&self.cfg) {
            self.push_log(format!("ذخیره لیست ناموفق بود: {e}"));
        }
    }

    fn push_log(&mut self, s: String) {
        let time = clock();
        self.log.push(format!("{time}  {s}"));
        if self.log.len() > 2000 {
            self.log.drain(..500);
        }
    }

    fn reset_status(&mut self) {
        self.status = self.cfg.apps.iter().map(initial_status).collect();
    }

    fn visible(&self) -> Vec<usize> {
        let q = self.search.trim().to_lowercase();
        (0..self.cfg.apps.len())
            .filter(|&i| {
                let a = &self.cfg.apps[i];
                self.category.as_ref().is_none_or(|c| &a.category == c)
                    && (q.is_empty() || a.name.to_lowercase().contains(&q) || a.source().to_lowercase().contains(&q))
            })
            .collect()
    }

    fn selected_count(&self) -> usize {
        self.cfg.apps.iter().filter(|a| a.selected).count()
    }

    fn ordered_selection(&self) -> Vec<usize> {
        let mut idx: Vec<usize> = (0..self.cfg.apps.len()).filter(|&i| self.cfg.apps[i].selected).collect();
        idx.sort_by_key(|&i| (config::sort_key(&self.cfg.apps[i].category), i));
        idx
    }

    fn set_status(&mut self, i: usize, text: &str, tone: Tone) {
        if let Some(s) = self.status.get_mut(i) {
            *s = RowStatus { text: text.into(), tone: Some(tone) };
        }
    }

    fn show_outcome(&mut self, i: usize, o: Outcome) {
        match o {
            Outcome::Success => self.set_status(i, "نصب شد", Tone::Success),
            Outcome::AlreadyInstalled => self.set_status(i, "از قبل نصب بود", Tone::Muted),
            Outcome::RebootRequired => self.set_status(i, "نصب شد، ری‌استارت لازم است", Tone::Success),
            Outcome::ManualAction => self.set_status(i, "نیاز به اقدام دستی", Tone::Warning),
            Outcome::Skipped => self.set_status(i, "لغو شد", Tone::Muted),
            Outcome::Failed => self.set_status(i, "ناموفق", Tone::Danger),
        }
    }

    fn open_edit(&mut self, index: Option<usize>) {
        let e = match index {
            Some(i) => self.cfg.apps[i].clone(),
            None => AppEntry {
                name: String::new(),
                category: self.category.clone().unwrap_or_else(|| config::categories(&self.cfg).last().cloned().unwrap_or_default()),
                kind: AppType::Winget,
                source: None,
                args: None,
                selected: true,
            },
        };
        self.modal = Some(Modal::Edit(Box::new(EditState {
            index,
            name: e.name.clone(),
            kind: e.kind,
            source: e.source().to_string(),
            args: e.args().to_string(),
            category: config::strip_number(&e.category).to_string(),
            selected: e.selected,
            results: None,
            results_note: String::new(),
            searching: false,
            last_query: String::new(),
            picked: None,
            invalid: None,
            note: String::new(),
        })));
    }

    // ================================================================== update

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::System(w, g) => {
                self.winget = Some(w);
                self.gpu = g;
            }
            Message::Nav(c) => {
                self.category = c;
                self.hovered = None;
            }
            Message::Search(s) => self.search = s,
            Message::Hover(h) => self.hovered = h,
            Message::Toggle(i) => {
                if !self.running {
                    self.cfg.apps[i].selected = !self.cfg.apps[i].selected;
                    self.save();
                }
            }
            Message::SelectVisible(v) => {
                if !self.running {
                    for i in self.visible() {
                        self.cfg.apps[i].selected = v;
                    }
                    self.save();
                }
            }
            Message::Add => {
                if !self.running {
                    self.open_edit(None);
                    return iced::widget::operation::focus("edit-name");
                }
            }
            Message::Edit(i) => {
                if !self.running {
                    self.open_edit(Some(i));
                }
            }
            Message::AskDelete(i) => {
                if !self.running {
                    self.modal = Some(Modal::Confirm {
                        title: format!("حذف «{}»", self.cfg.apps[i].name),
                        message: "این برنامه از لیست شما حذف می‌شود.".into(),
                        action_label: "حذف".into(),
                        action: Confirm::Delete(i),
                    });
                }
            }
            Message::ConfirmYes => {
                if let Some(Modal::Confirm { action, .. }) = self.modal.take() {
                    match action {
                        Confirm::Delete(i) => {
                            self.cfg.apps.remove(i);
                            self.save();
                            self.reset_status();
                            self.hovered = None;
                            if let Some(c) = &self.category {
                                if !self.cfg.apps.iter().any(|a| &a.category == c) {
                                    self.category = None;
                                }
                            }
                        }
                        Confirm::Exit => return iced::exit(),
                    }
                }
            }
            Message::CloseModal => self.modal = None,
            Message::OpenFolder => {
                config::ensure_folders();
                installer::open_folder(&config::installers_dir());
            }
            Message::ToggleLog => self.show_log = !self.show_log,
            Message::CloseRequested(id) => {
                if self.running {
                    self.modal = Some(Modal::Confirm {
                        title: "نصب در حال انجام است".into(),
                        message: "اگر خارج شوید، برنامه‌ای که در حال نصب است ممکن است ناقص بماند.".into(),
                        action_label: "خروج".into(),
                        action: Confirm::Exit,
                    });
                } else {
                    return window::close(id);
                }
            }
            Message::Install => return self.start_install(),
            Message::Stop => {
                self.cancel.store(true, Ordering::Relaxed);
                self.footer = Some((self.footer.clone().map(|f| f.0).unwrap_or_default(), "بعد از اتمام مورد فعلی متوقف می‌شود.".into()));
            }
            Message::Installer(ev) => self.on_install_event(ev),

            // ---------------------------------------------------------- edit modal
            Message::EName(s) => self.with_edit(|e| { e.name = s; e.invalid = None; }),
            Message::EKind(k) => self.with_edit(|e| {
                e.kind = k;
                e.results = None;
                e.invalid = None;
                if k == AppType::Gpu && e.name.trim().is_empty() {
                    e.name = "درایور کارت گرافیک".into();
                }
                if k == AppType::Keyboard && e.name.trim().is_empty() {
                    e.name = "کیبورد فارسی (Persian Layout)".into();
                }
            }),
            Message::ESource(s) => self.with_edit(|e| { e.source = s; e.invalid = None; }),
            Message::EArgs(s) => self.with_edit(|e| e.args = s),
            Message::ECategory(s) => self.with_edit(|e| e.category = s),
            Message::ESearch => {
                if let Some(Modal::Edit(e)) = &mut self.modal {
                    let q = if e.source.trim().is_empty() { e.name.trim().to_string() } else { e.source.trim().to_string() };
                    if q.is_empty() || e.searching {
                        return Task::none();
                    }
                    e.searching = true;
                    e.results = Some(Vec::new());
                    e.results_note = format!("در حال جستجوی «{q}»");
                    e.last_query = q.clone();
                    e.picked = None;
                    let q2 = q.clone();
                    return Task::perform(
                        async move {
                            tokio::task::spawn_blocking(move || installer::winget_search(&q2))
                                .await
                                .unwrap_or_else(|e| Err(e.to_string()))
                        },
                        move |r| Message::EResults(q.clone(), r),
                    );
                }
            }
            Message::EResults(q, r) => self.with_edit(|e| {
                e.searching = false;
                match r {
                    Ok(list) => {
                        e.results_note = if list.is_empty() { format!("نتیجه‌ای برای «{q}» پیدا نشد.") } else { String::new() };
                        e.results = Some(list);
                    }
                    Err(err) => {
                        e.results = Some(Vec::new());
                        e.results_note = format!("winget اجرا نشد: {err}");
                    }
                }
            }),
            Message::EPick(i) => self.with_edit(|e| {
                if let Some((name, id, _)) = e.results.as_ref().and_then(|r| r.get(i)).cloned() {
                    e.source = id;
                    if e.name.trim().is_empty() || e.name.trim().eq_ignore_ascii_case(&e.last_query) {
                        e.name = name;
                    }
                    e.results = None;
                    e.invalid = None;
                }
            }),
            Message::EBrowse => {
                return Task::perform(
                    async {
                        let start = config::installers_dir();
                        rfd::AsyncFileDialog::new()
                            .add_filter("فایل نصبی", &["exe", "msi", "msix", "msixbundle", "appx", "appxbundle", "bat", "cmd", "ps1", "reg"])
                            .add_filter("همه فایل‌ها", &["*"])
                            .set_directory(start)
                            .pick_file()
                            .await
                            .map(|f| f.path().to_path_buf())
                    },
                    Message::EBrowsed,
                );
            }
            Message::EBrowsed(Some(path)) => self.with_edit(|e| {
                let (stored, note) = store_installer(&path);
                e.source = stored;
                e.note = note;
                e.invalid = None;
                if e.name.trim().is_empty() {
                    e.name = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                }
            }),
            Message::EBrowsed(None) => {}
            Message::ESave => self.save_edit(),

            // ---------------------------------------------------------- screenshots
            Message::ShotCapture => {
                return window::latest().and_then(window::screenshot).map(Message::ShotTaken);
            }
            Message::ShotTaken(shot) => return self.shot_taken(shot),
        }
        Task::none()
    }

    fn with_edit(&mut self, f: impl FnOnce(&mut EditState)) {
        if let Some(Modal::Edit(e)) = &mut self.modal {
            f(e);
        }
    }

    fn save_edit(&mut self) {
        let cats = config::categories(&self.cfg);
        let Some(Modal::Edit(e)) = &mut self.modal else { return };
        if e.name.trim().is_empty() {
            e.invalid = Some(Field::Name);
            return;
        }
        let needs_source = !matches!(e.kind, AppType::Gpu | AppType::Keyboard);
        let url_ok = e.kind != AppType::Url || e.source.trim().starts_with("http://") || e.source.trim().starts_with("https://");
        if needs_source && (e.source.trim().is_empty() || !url_ok) {
            e.invalid = Some(Field::Source);
            return;
        }
        let entry = AppEntry {
            name: e.name.trim().to_string(),
            category: config::resolve_category(&cats, &e.category),
            kind: e.kind,
            source: if needs_source { Some(e.source.trim().to_string()) } else { None },
            args: if matches!(e.kind, AppType::Local | AppType::Url) && !e.args.trim().is_empty() { Some(e.args.trim().to_string()) } else { None },
            selected: e.selected,
        };
        match e.index {
            Some(i) => self.cfg.apps[i] = entry,
            None => self.cfg.apps.push(entry),
        }
        self.modal = None;
        self.save();
        self.reset_status();
    }

    // ------------------------------------------------------------------ install

    fn start_install(&mut self) -> Task<Message> {
        let order = self.ordered_selection();
        if order.is_empty() || self.running {
            return Task::none();
        }
        self.reset_status();
        for &i in &order {
            self.set_status(i, "در صف", Tone::Muted);
        }
        self.running = true;
        self.summary = None;
        self.cancel = Arc::new(AtomicBool::new(false));
        self.progress = (0, order.len());
        self.footer = Some(("آماده‌سازی".into(), String::new()));
        self.push_log("—— شروع نصب ——".into());

        let jobs: Vec<(usize, AppEntry)> = order.iter().map(|&i| (i, self.cfg.apps[i].clone())).collect();
        let cancel = self.cancel.clone();
        let (tx, rx) = futures::channel::mpsc::unbounded::<InstallEvent>();

        std::thread::spawn(move || {
            let log_tx = tx.clone();
            let engine = Engine::new(move |s| { let _ = log_tx.unbounded_send(InstallEvent::Log(s)); }, cancel.clone());
            let needs_winget = jobs.iter().any(|(_, e)| matches!(e.kind, AppType::Winget | AppType::Gpu));
            let winget_ok = if needs_winget {
                let v = engine.ensure_winget();
                let ok = v.is_some();
                let _ = tx.unbounded_send(InstallEvent::Winget(v));
                ok
            } else {
                true
            };
            for (i, e) in jobs {
                if cancel.load(Ordering::Relaxed) {
                    let _ = tx.unbounded_send(InstallEvent::Done(i, Outcome::Skipped));
                    continue;
                }
                let _ = tx.unbounded_send(InstallEvent::Start(i));
                let outcome = if e.kind == AppType::Winget && !winget_ok {
                    let _ = tx.unbounded_send(InstallEvent::Log("    رد شد: winget در دسترس نیست.".into()));
                    Outcome::Failed
                } else {
                    engine.install(&e)
                };
                let _ = tx.unbounded_send(InstallEvent::Done(i, outcome));
            }
            let _ = tx.unbounded_send(InstallEvent::Finished);
        });

        Task::stream(rx).map(Message::Installer)
    }

    fn on_install_event(&mut self, ev: InstallEvent) {
        match ev {
            InstallEvent::Log(s) => self.push_log(s),
            InstallEvent::Winget(v) => self.winget = Some(v),
            InstallEvent::Start(i) => {
                let n = self.progress.0 + 1;
                self.set_status(i, "در حال نصب", Tone::Running);
                self.footer = Some((format!("در حال نصب {}", self.cfg.apps[i].name), format!("{} از {}", fa::num(n), fa::num(self.progress.1))));
                self.push_log(format!("[{}/{}] {}", n, self.progress.1, self.cfg.apps[i].name));
            }
            InstallEvent::Done(i, o) => {
                self.progress.0 += 1;
                self.show_outcome(i, o);
            }
            InstallEvent::Finished => self.finish(),
        }
    }

    fn finish(&mut self) {
        self.running = false;
        let count = |want: &[&str]| self.status.iter().filter(|s| want.contains(&s.text.as_str())).count();
        let ok = count(&["نصب شد", "نصب شد، ری‌استارت لازم است"]);
        let reboot = count(&["نصب شد، ری‌استارت لازم است"]);
        let already = count(&["از قبل نصب بود"]);
        let manual = count(&["نیاز به اقدام دستی"]);
        let failed = count(&["ناموفق"]);
        let skipped = count(&["لغو شد"]);
        let mut parts = Vec::new();
        if ok > 0 { parts.push(format!("{} نصب شد", fa::num(ok))); }
        if already > 0 { parts.push(format!("{} از قبل نصب بود", fa::num(already))); }
        if manual > 0 { parts.push(format!("{} نیاز به اقدام دستی", fa::num(manual))); }
        if failed > 0 { parts.push(format!("{} ناموفق", fa::num(failed))); }
        if skipped > 0 { parts.push(format!("{} لغو شد", fa::num(skipped))); }
        let summary = parts.join(" · ");
        self.push_log(format!("—— پایان ——  {summary}"));
        let mut sub = summary.clone();
        if reboot > 0 { sub.push_str(" · ویندوز را ری‌استارت کنید"); }
        if failed > 0 {
            sub.push_str(" · جزئیات در گزارش");
            self.show_log = true;
        }
        self.footer = Some(("نصب تمام شد".into(), sub));
        self.summary = Some(summary);
    }

    // ================================================================== view

    pub fn view(&self) -> Element<'_, Message> {
        let p = self.p;
        let body = rtl(vec![
            self.sidebar(),
            container(space()).width(1).height(Length::Fill).style(th::panel(p.border)).into(),
            self.main(),
        ]);
        let base: Element<Message> = container(body).width(Length::Fill).height(Length::Fill).style(th::panel(p.bg)).into();

        match &self.modal {
            None => base,
            Some(m) => {
                let card: Element<Message> = match m {
                    Modal::Edit(e) => self.edit_view(e),
                    Modal::Confirm { title, message, action_label, .. } => self.dialog(title, message, Some(action_label), "انصراف"),
                    Modal::Info { title, message } => self.dialog(title, message, None, "باشه"),
                };
                let backdrop = mouse_area(container(space()).width(Length::Fill).height(Length::Fill).style(th::panel(p.overlay)))
                    .on_press(Message::CloseModal);
                stack![base, backdrop, opaque(container(card).center(Length::Fill).padding(24))].into()
            }
        }
    }

    // ------------------------------------------------------------------ sidebar

    fn sidebar(&self) -> Element<'_, Message> {
        let p = self.p;
        let brand = rtl(vec![
            image(image::Handle::from_bytes(LOGO)).width(24).height(24).into(),
            space().width(10).into(),
            text("یورگت").size(16).font(SEMIBOLD).color(p.text).into(),
        ])
        .width(Length::Shrink)
        .align_y(Alignment::Center);

        let mut nav = Column::new().spacing(2);
        nav = nav.push(self.nav_item(Icon::Grid, "همه برنامه‌ها".into(), None));
        for c in config::categories(&self.cfg) {
            nav = nav.push(self.nav_item(crate::icons::category_icon(&c), config::strip_number(&c).to_string(), Some(c.clone())));
        }

        let winget_ok = matches!(self.winget, Some(Some(_)));
        let winget_text = match &self.winget {
            None => "در حال بررسی winget".to_string(),
            Some(Some(v)) => format!("winget {v}"),
            Some(None) => "winget پیدا نشد".to_string(),
        };
        let dot_color = match &self.winget {
            None => p.text3,
            Some(Some(_)) => p.success,
            Some(None) => p.warning,
        };
        let _ = winget_ok;

        let system = column![
            label_right("سیستم", p).padding(Padding { right: 8.0, bottom: 6.0, ..Padding::ZERO }),
            container(rtl(vec![
                container(dot(8.0, dot_color)).width(16).center_x(16).into(),
                space().width(10).into(),
                rt(text(winget_text).size(13).color(p.text_nav)).into(),
            ]).align_y(Alignment::Center)).height(32).padding([0, 8]).align_y(Alignment::Center),
            container(rtl(vec![
                icon(Icon::Monitor, 16.0, p.text2).into(),
                space().width(10).into(),
                rt(text(self.gpu.clone()).size(13).color(p.text_nav).wrapping(text::Wrapping::None)).into(),
            ]).align_y(Alignment::Center)).height(32).padding([0, 8]).align_y(Alignment::Center),
            button(rtl(vec![
                icon(Icon::FolderOpen, 16.0, p.text2).into(),
                space().width(10).into(),
                rt(text("پوشه فایل‌های نصبی").size(13)).into(),
            ]).align_y(Alignment::Center).height(Length::Fill))
            .on_press(Message::OpenFolder)
            .height(32)
            .padding([0, 8])
            .width(Length::Fill)
            .style(th::nav(p, false)),
        ]
        .spacing(0);

        container(
            column![
                container(brand).width(Length::Fill).align_x(iced::Right).padding(Padding { top: 18.0, bottom: 20.0, left: 8.0, right: 8.0 }),
                label_right("دسته‌ها", p).padding(Padding { right: 8.0, bottom: 6.0, ..Padding::ZERO }),
                scrollable(nav).height(Length::Fill).style(th::thin_scroll(p)),
                system,
            ]
            .padding(Padding { left: 8.0, right: 8.0, bottom: 14.0, top: 0.0 }),
        )
        .width(248)
        .height(Length::Fill)
        .style(th::panel(p.bg_subtle))
        .into()
    }

    fn nav_item(&self, ic: Icon, name: String, category: Option<String>) -> Element<'_, Message> {
        let p = self.p;
        let apps = self.cfg.apps.iter().filter(|a| category.as_ref().is_none_or(|c| &a.category == c));
        let (sel, total) = apps.fold((0, 0), |(s, t), a| (s + a.selected as usize, t + 1));
        let selected = self.category == category;
        button(
            rtl(vec![
                icon(ic, 16.0, p.text2).into(),
                space().width(10).into(),
                rt(text(name).size(14).color(p.text_nav).wrapping(text::Wrapping::None)).into(),
                space().width(8).into(),
                text(format!("{} از {}", fa::num(sel), fa::num(total))).size(12.5).color(p.text3).into(),
            ])
            .align_y(Alignment::Center).height(Length::Fill),
        )
        .on_press(Message::Nav(category))
        .width(Length::Fill)
        .height(32)
        .padding([0, 8])
        .style(th::nav(p, selected))
        .into()
    }

    // ------------------------------------------------------------------ main

    fn main(&self) -> Element<'_, Message> {
        let p = self.p;
        let title = self.category.as_deref().map(config::strip_number).unwrap_or("همه برنامه‌ها").to_string();
        let scope: Vec<&AppEntry> = self.cfg.apps.iter().filter(|a| self.category.as_ref().is_none_or(|c| &a.category == c)).collect();
        let count_text = format!("{} از {} انتخاب شده", fa::num(scope.iter().filter(|a| a.selected).count()), fa::num(scope.len()));

        let small_ghost = |label: &'static str, msg: Message| {
            button(container(text(label).size(12.5)).center_y(Length::Fill)).on_press_maybe((!self.running).then_some(msg)).padding([0, 4]).height(22).style(th::ghost(p))
        };

        let heading = column![
            rt(text(title).size(16).font(SEMIBOLD).color(p.text)),
            rtl(vec![
                text(count_text).size(12.5).color(p.text2).into(),
                text(" · ").size(12.5).color(p.text3).into(),
                small_ghost("انتخاب همه", Message::SelectVisible(true)).into(),
                small_ghost("هیچ‌کدام", Message::SelectVisible(false)).into(),
                space().width(Length::Fill).into(),
            ])
            .align_y(Alignment::Center),
        ]
        .spacing(2)
        .width(Length::Fill);

        let search = stack![
            text_input("جستجو", &self.search)
                .on_input(Message::Search)
                .padding(Padding { top: 6.0, bottom: 6.0, left: 10.0, right: 32.0 })
                .size(14)
                .align_x(iced::Right)
                .style(th::search_input(p)),
            container(icon(Icon::Search, 14.0, p.text3)).height(Length::Fill).width(Length::Fill).align_right(Length::Fill).align_y(Alignment::Center).padding(Padding { right: 11.0, ..Padding::ZERO }),
        ]
        .width(220);

        let add = button(
            rtl(vec![icon(Icon::Plus, 16.0, p.text).into(), space().width(6).into(), text("افزودن برنامه").size(14).font(MEDIUM).into()]).width(Length::Shrink)
                .align_y(Alignment::Center).height(Length::Fill),
        )
        .on_press_maybe((!self.running).then_some(Message::Add))
        .padding([0, 12])
        .height(32)
        .style(th::secondary(p));

        let topbar = container(rtl(vec![heading.into(), search.into(), space().width(8).into(), add.into()]).align_y(Alignment::Center))
            .padding([0, 24])
            .height(64)
            .align_y(Alignment::Center)
            .width(Length::Fill);

        // list
        let visible = self.visible();
        let mut list = Column::new().padding(Padding { top: 8.0, bottom: 16.0, left: 12.0, right: 12.0 });
        if self.category.is_none() {
            for c in config::categories(&self.cfg) {
                let rows: Vec<usize> = visible.iter().copied().filter(|&i| self.cfg.apps[i].category == c).collect();
                if rows.is_empty() {
                    continue;
                }
                list = list.push(
                    rt(text(config::strip_number(&c).to_string()).size(12.5).color(p.text2)),
                );
                list = list.push(space().height(6));
                for i in rows {
                    list = list.push(self.app_row(i));
                }
                list = list.push(space().height(12));
            }
        } else {
            for &i in &visible {
                list = list.push(self.app_row(i));
            }
        }

        let list_area: Element<Message> = if visible.is_empty() {
            container(
                column![
                    icon(Icon::Search, 20.0, p.text3),
                    text("برنامه‌ای پیدا نشد").size(14).color(p.text),
                    text("عبارت دیگری را جستجو کنید یا برنامه جدیدی اضافه کنید.").size(12.5).color(p.text2),
                ]
                .spacing(6)
                .align_x(Alignment::Center),
            )
            .center(Length::Fill)
            .into()
        } else {
            scrollable(list).height(Length::Fill).width(Length::Fill).style(th::thin_scroll(p)).into()
        };

        let mut main = Column::new()
            .push(topbar)
            .push(hline(p.hairline))
            .push(container(list_area).height(Length::Fill));

        if self.show_log {
            let log_text = self.log.join("\n");
            main = main.push(hline(p.hairline)).push(
                container(
                    scrollable(container(text(log_text).size(12).font(MONO).color(p.text2)).padding([12, 20]).width(Length::Fill))
                        .anchor_bottom()
                        .height(Length::Fill)
                        .style(th::thin_scroll(p)),
                )
                .height(190)
                .style(th::panel(p.bg_subtle)),
            );
        }
        main = main.push(self.footer_view());
        container(main).width(Length::Fill).height(Length::Fill).into()
    }

    fn app_row(&self, i: usize) -> Element<'_, Message> {
        let p = self.p;
        let a = &self.cfg.apps[i];
        let hovered = self.hovered == Some(i);
        let st = &self.status[i];

        let check = container(if a.selected { Element::from(icon(Icon::Check, 13.0, p.primary_text)) } else { space().into() })
            .width(18)
            .height(18)
            .center_x(18)
            .center_y(18)
            .style(th::check_box(p, a.selected, hovered));

        let tile = container(icon(a.kind.icon(), 16.0, p.text2)).width(32).height(32).center_x(32).center_y(32).style(th::rounded(p.chip, 8.0));

        let names = column![
            rt(text(a.name.clone()).size(14).font(MEDIUM).color(p.text).wrapping(text::Wrapping::None)),
            rt(text(subtitle(a)).size(12.5).color(p.text2).wrapping(text::Wrapping::None)),
        ]
        .spacing(1)
        .width(Length::Fill);

        let mut parts: Vec<Element<Message>> = vec![
            container(check).width(24).center_x(24).into(),
            space().width(10).into(),
            tile.into(),
            space().width(12).into(),
            names.into(),
        ];
        if let Some(tone) = st.tone {
            if !st.text.is_empty() {
                parts.push(space().width(16).into());
                parts.push(
                    rtl(vec![dot(6.0, self.tone_color(tone)).into(), space().width(8).into(), text(st.text.clone()).size(12.5).color(p.text2).into()])
                        .width(Length::Shrink)
                        .align_y(Alignment::Center)
                        .into(),
                );
            }
        }
        if hovered && !self.running {
            parts.push(space().width(8).into());
            parts.push(
                rtl(vec![
                    icon_button(Icon::Pencil, p, Message::Edit(i)).into(),
                    icon_button(Icon::Trash, p, Message::AskDelete(i)).into(),
                ])
                .width(Length::Shrink)
                .spacing(2)
                .into(),
            );
        }

        let body = rtl(parts).align_y(Alignment::Center).height(56);
        mouse_area(
            button(body)
                .on_press(Message::Toggle(i))
                .padding(Padding { left: 8.0, right: 10.0, top: 0.0, bottom: 0.0 })
                .width(Length::Fill)
                .style(th::row_style(p, hovered)),
        )
        .on_enter(Message::Hover(Some(i)))
        .on_exit(Message::Hover(None))
        .on_double_click(Message::Edit(i))
        .into()
    }

    fn tone_color(&self, t: Tone) -> Color {
        let p = self.p;
        match t {
            Tone::Muted => p.text3,
            Tone::Running => p.accent,
            Tone::Success => p.success,
            Tone::Warning => p.warning,
            Tone::Danger => p.danger,
        }
    }

    fn footer_view(&self) -> Element<'_, Message> {
        let p = self.p;
        let sel = self.selected_count();
        let (line1, line2) = match &self.footer {
            Some(f) => f.clone(),
            None => (
                if sel == 0 { "برنامه‌ای انتخاب نشده".to_string() } else { format!("{} برنامه آماده نصب", fa::num(sel)) },
                "به ترتیب دسته‌ها نصب می‌شوند. برنامه‌هایی که از قبل نصب‌اند رد می‌شوند.".to_string(),
            ),
        };
        let texts = column![
            rt(text(line1).size(14).color(p.text).wrapping(text::Wrapping::None)),
            rt(text(line2).size(12.5).color(p.text2).wrapping(text::Wrapping::None)),
        ]
        .spacing(2)
        .width(Length::Fill);

        let log_btn = button(container(text("گزارش").size(14)).center_y(Length::Fill)).on_press(Message::ToggleLog).padding([0, 12]).height(36).style(th::ghost(p));
        let action: Element<Message> = if self.running {
            button(container(text("توقف").size(14).font(MEDIUM)).center_y(Length::Fill))
                .on_press_maybe((!self.cancel.load(Ordering::Relaxed)).then_some(Message::Stop))
                .padding([0, 16])
                .height(36)
                .style(th::secondary(p))
                .into()
        } else {
            let label = if sel == 0 { "نصب".to_string() } else { format!("نصب {} برنامه", fa::num(sel)) };
            button(
                rtl(vec![icon(Icon::Download, 16.0, p.primary_text).into(), space().width(8).into(), text(label).size(14).font(MEDIUM).into()]).width(Length::Shrink)
                    .align_y(Alignment::Center)
                    .height(Length::Fill),
            )
            .on_press_maybe((sel > 0).then_some(Message::Install))
            .padding([0, 16])
            .height(36)
            .style(th::primary(p))
            .into()
        };

        let content = container(
            rtl(vec![texts.into(), space().width(24).into(), log_btn.into(), space().width(8).into(), action])
                .align_y(Alignment::Center),
        )
        .padding([0, 24])
        .height(Length::Fill)
        .align_y(Alignment::Center);

        // progress line along the top edge, filling from the right
        let top: Element<Message> = if self.running && self.progress.1 > 0 {
            let done = self.progress.0.min(self.progress.1) as u16;
            let left = (self.progress.1 as u16).saturating_sub(done);
            row![
                container(space()).width(Length::FillPortion(left.max(0))).height(2).style(th::panel(p.chip)),
                container(space()).width(Length::FillPortion(done.max(0))).height(2).style(th::panel(p.primary)),
            ]
            .into()
        } else {
            hline(p.hairline)
        };

        column![top, content].height(68).into()
    }

    // ------------------------------------------------------------------ modals

    fn dialog<'a>(&self, title: &'a str, message: &'a str, action: Option<&'a String>, close_label: &'a str) -> Element<'a, Message> {
        let p = self.p;
        let mut buttons: Vec<Element<Message>> = vec![space().width(Length::Fill).into()];
        buttons.push(button(container(text(close_label).size(14).font(MEDIUM)).center_y(Length::Fill)).on_press(Message::CloseModal).padding([0, 16]).height(36).style(if action.is_some() { th::ghost(p) } else { th::ghost(p) }).into());
        if let Some(a) = action {
            buttons.push(space().width(8).into());
            buttons.push(button(container(text(a.clone()).size(14).font(MEDIUM)).center_y(Length::Fill)).on_press(Message::ConfirmYes).padding([0, 16]).height(36).style(th::primary(p)).into());
        }
        container(
            column![
                rt(text(title).size(16).font(SEMIBOLD).color(p.text)),
                space().height(8),
                rt(text(message).size(14).color(p.text2).line_height(1.6)),
                space().height(22),
                rtl(buttons).align_y(Alignment::Center),
            ]
            .width(420),
        )
        .padding(Padding { top: 22.0, bottom: 20.0, left: 24.0, right: 24.0 })
        .style(th::card(p, 14.0))
        .into()
    }

    fn edit_view<'a>(&'a self, e: &'a EditState) -> Element<'a, Message> {
        let p = self.p;
        let heading = if e.index.is_some() { "ویرایش برنامه" } else { "افزودن برنامه" };

        let kinds: Vec<Element<Message>> = AppType::ALL
            .iter()
            .map(|&k| {
                button(container(text(k.label()).size(13).font(if e.kind == k { MEDIUM } else { th::FONT })).center_y(Length::Fill))
                    .on_press(Message::EKind(k))
                    .padding([0, 10])
                    .height(30)
                    .style(th::chip(p, e.kind == k))
                    .into()
            })
            .collect();

        let mut col = Column::new()
            .push(rt(text(heading).size(16).font(SEMIBOLD).color(p.text)))
            .push(space().height(20))
            .push(field_label("روش نصب", p))
            .push(rtl(kinds).spacing(6))
            .push(space().height(16))
            .push(field_label("نام", p))
            .push(
                text_input("مثلاً Google Chrome", &e.name)
                    .id("edit-name")
                    .on_input(Message::EName)
                    .on_submit(Message::ESave)
                    .padding([8, 10])
                    .size(14)
                    .align_x(iced::Right)
                    .style(th::input(p, e.invalid == Some(Field::Name))),
            )
            .push(space().height(16));

        let (source_label, placeholder, hint) = match e.kind {
            AppType::Winget => ("شناسه winget", "Google.Chrome", "اسم برنامه را بنویسید و «جستجو» را بزنید تا شناسه پیدا شود. برای نصب چند بسته با هم، شناسه‌ها را با فاصله جدا کنید."),
            AppType::Local => ("مسیر فایل", r"Installers\NetMod.exe", "فایل نصبی در پوشه Installers کنار یورگت نگه داشته می‌شود تا روی ویندوز بعدی هم پیدا شود. اگر پارامتر نصب بی‌صدا را نمی‌دانید، خالی بگذارید تا نصب‌کننده عادی باز شود."),
            AppType::Url => ("لینک دانلود", "https://example.com/setup.exe", "لینک مستقیم فایل exe یا msi. فایل هر بار دانلود و اجرا می‌شود."),
            AppType::Command => ("دستور", "DISM /Online /Enable-Feature /FeatureName:NetFx3 /All", "این دستور با cmd و دسترسی مدیر اجرا می‌شود."),
            AppType::Gpu => ("", "", "کارت گرافیک خودکار تشخیص داده می‌شود. اگر فایل درایوری که اسمش nvidia، amd یا intel دارد در پوشه Installers\\Drivers باشد، همان نصب می‌شود. وگرنه برای Intel ابزار رسمی Intel نصب و برای NVIDIA و AMD صفحه دانلود رسمی باز می‌شود."),
            AppType::Keyboard => ("", "", "چیدمان کیبورد Persian Layout داخل خود یورگت است و فایل جداگانه لازم ندارد. بعد از نصب، از نوار زبان ویندوز یا با Win+Space انتخابش کنید. با Shift+Space نیم‌فاصله می‌زند."),
        };

        if !matches!(e.kind, AppType::Gpu | AppType::Keyboard) {
            let input = text_input(placeholder, &e.source)
                .on_input(Message::ESource)
                .padding([8, 10])
                .size(13.5)
                .font(MONO)
                .style(th::input(p, e.invalid == Some(Field::Source)));
            let input = if e.kind == AppType::Winget { input.on_submit(Message::ESearch) } else { input.on_submit(Message::ESave) };
            let mut src_row: Vec<Element<Message>> = vec![input.into()];
            match e.kind {
                AppType::Winget => {
                    src_row.push(space().width(8).into());
                    src_row.push(
                        button(rtl(vec![icon(Icon::Search, 15.0, p.text).into(), space().width(6).into(), text("جستجو").size(14).font(MEDIUM).into()]).width(Length::Shrink).align_y(Alignment::Center).height(Length::Fill))
                            .on_press_maybe((!e.searching).then_some(Message::ESearch))
                            .padding([0, 12])
                            .height(36)
                            .style(th::secondary(p))
                            .into(),
                    );
                }
                AppType::Local => {
                    src_row.push(space().width(8).into());
                    src_row.push(
                        button(container(text("انتخاب فایل").size(14).font(MEDIUM)).center_y(Length::Fill))
                            .on_press(Message::EBrowse)
                            .padding([0, 12])
                            .height(36)
                            .style(th::secondary(p))
                            .into(),
                    );
                }
                _ => {}
            }
            col = col.push(field_label(source_label, p)).push(rtl(src_row).align_y(Alignment::Center));

            if let (AppType::Winget, Some(results)) = (e.kind, &e.results) {
                let mut list = Column::new().spacing(2);
                for (i, (name, id, version)) in results.iter().enumerate() {
                    list = list.push(
                        button(
                            rtl(vec![
                                column![
                                    rt(text(name.clone()).size(13.5).color(p.text)),
                                    rt(text(id.clone()).size(12).font(MONO).color(p.text2)),
                                ]
                                .width(Length::Fill)
                                .into(),
                                space().width(12).into(),
                                text(version.clone()).size(12).color(p.text3).into(),
                            ])
                            .align_y(Alignment::Center),
                        )
                        .on_press(Message::EPick(i))
                        .padding([6, 10])
                        .width(Length::Fill)
                        .style(th::result_item(p, e.picked == Some(i))),
                    );
                }
                let inner: Element<Message> = if results.is_empty() {
                    container(rt(text(e.results_note.clone()).size(12.5).color(p.text2))).padding([8, 10]).into()
                } else {
                    scrollable(list).height(Length::Shrink).style(th::thin_scroll(p)).into()
                };
                col = col.push(space().height(6)).push(container(container(inner).max_height(196)).padding(4).style(th::outlined(p, 10.0)));
            }
            col = col.push(space().height(6));
        }

        col = col.push(rt(text(hint).size(12.5).color(p.text2).line_height(1.6)));
        if !e.note.is_empty() {
            col = col.push(rt(text(e.note.clone()).size(12.5).color(p.success)));
        }
        col = col.push(space().height(16));

        if matches!(e.kind, AppType::Local | AppType::Url) {
            col = col
                .push(field_label("پارامتر نصب بی‌صدا (اختیاری)", p))
                .push(text_input("/S", &e.args).on_input(Message::EArgs).padding([8, 10]).size(13.5).font(MONO).style(th::input(p, false)))
                .push(space().height(16));
        }

        let cats = config::categories(&self.cfg);
        // iced wraps rows left to right, so RTL lines are split here, in reading
        // order, by an estimate of each chip's width (12.5px Vazirmatn ≈ 5.6px a letter).
        let mut chip_lines: Vec<Vec<Element<Message>>> = vec![Vec::new()];
        let mut line_width = 0.0;
        for c in &cats {
            let name = config::strip_number(c).to_string();
            let width = name.chars().count() as f32 * 5.6 + 16.0 + 6.0;
            if line_width + width > 590.0 && line_width > 0.0 {
                chip_lines.push(Vec::new());
                line_width = 0.0;
            }
            line_width += width;
            chip_lines.last_mut().unwrap().push(
                button(container(text(name.clone()).size(12.5)).center_y(Length::Fill))
                    .on_press(Message::ECategory(name.clone()))
                    .padding([0, 8])
                    .height(26)
                    .style(th::chip(p, e.category.trim() == name))
                    .into(),
            );
        }
        let chips = chip_lines.into_iter().fold(Column::new().spacing(6), |col, line| {
            col.push(container(Row::with_children(line.into_iter().rev()).spacing(6)).width(Length::Fill).align_right(Length::Fill))
        });
        col = col
            .push(field_label("دسته", p))
            .push(text_input("سایر", &e.category).on_input(Message::ECategory).on_submit(Message::ESave).padding([8, 10]).size(14).align_x(iced::Right).style(th::input(p, false)))
            .push(space().height(8))
            .push(chips);

        let footer = rtl(vec![
            space().width(Length::Fill).into(),
            button(container(text("انصراف").size(14).font(MEDIUM)).center_y(Length::Fill)).on_press(Message::CloseModal).padding([0, 16]).height(36).style(th::secondary(p)).into(),
            space().width(8).into(),
            button(container(text("ذخیره").size(14).font(MEDIUM)).center_y(Length::Fill)).on_press(Message::ESave).padding([0, 16]).height(36).style(th::primary(p)).into(),
        ]);
        col = col.push(space().height(20)).push(footer);

        container(scrollable(col.width(600)).style(th::thin_scroll(p)))
            .padding(Padding { top: 22.0, bottom: 20.0, left: 24.0, right: 24.0 })
            .max_height(720)
            .style(th::card(p, 14.0))
            .into()
    }

    // ================================================================== screenshots

    /// Puts the window in a demo state for screenshot `step`; false when done.
    pub fn shot_state(&mut self, step: usize) -> bool {
        let dark = step >= 3;
        *self = {
            let mut a = App::with(config::defaults(), dark, true);
            a.shot = self.shot.take();
            a
        };
        self.winget = Some(Some("v1.12.350".into()));
        self.gpu = "NVIDIA GeForce RTX 4060".into();
        match step % 3 {
            0 => {}
            1 => {
                let sel = self.ordered_selection();
                let results = [Outcome::ManualAction, Outcome::Success, Outcome::AlreadyInstalled, Outcome::Success, Outcome::RebootRequired, Outcome::Success];
                for (n, &i) in sel.iter().enumerate() {
                    if n < results.len() {
                        self.show_outcome(i, results[n]);
                    } else if n == results.len() {
                        self.set_status(i, "در حال نصب", Tone::Running);
                    } else {
                        self.set_status(i, "در صف", Tone::Muted);
                    }
                }
                self.running = true;
                self.progress = (results.len(), sel.len());
                self.footer = Some((format!("در حال نصب {}", self.cfg.apps[sel[results.len()]].name), format!("{} از {}", fa::num(results.len() + 1), fa::num(sel.len()))));
                for l in [
                    "[7/11] Free Download Manager",
                    "    Found Free Download Manager [SoftDeluxe.FreeDownloadManager] Version 6.30.0",
                    "    This application is licensed to you by its owner.",
                    "    Downloading https://files2.freedownloadmanager.org/6/latest/fdm_x64_setup.exe",
                    "    Successfully verified installer hash",
                    "    Starting package install...",
                ] {
                    self.push_log(l.into());
                }
                self.show_log = true;
            }
            _ => {
                self.open_edit(None);
                if let Some(Modal::Edit(e)) = &mut self.modal {
                    e.name = "Telegram".into();
                    e.source = "Telegram".into();
                    e.category = "پیام‌رسان و تماس".into();
                    e.last_query = "Telegram".into();
                    e.results = Some(vec![
                        ("Telegram Desktop".into(), "Telegram.TelegramDesktop".into(), "6.3.4".into()),
                        ("Unigram".into(), "UnigramDev.Unigram".into(), "11.14".into()),
                        ("Telegram Desktop Beta".into(), "Telegram.TelegramDesktop.Beta".into(), "6.4.1".into()),
                    ]);
                    e.picked = Some(1);
                }
            }
        }
        step < 6
    }

    fn shot_taken(&mut self, shot: window::Screenshot) -> Task<Message> {
        let Some(s) = &self.shot else { return Task::none() };
        let names = ["light", "installing-light", "add-app-light", "dark", "installing-dark", "add-app-dark"];
        let step = s.step;
        let path = s.dir.join(format!("{}.png", names[step]));
        if let Err(e) = save_png(&path, &shot) {
            eprintln!("screenshot failed: {e}");
            std::process::exit(1);
        }
        println!("saved {}", path.display());
        let next = step + 1;
        if let Some(s) = &mut self.shot {
            s.step = next;
        }
        if next >= names.len() || !self.shot_state(next) {
            return iced::exit();
        }
        delay(Message::ShotCapture, 900)
    }
}

// ====================================================================== small pieces

/// Right-aligns a text in the full width. (iced 0.14 drops RTL text that is
/// itself `width(Fill)` + right-aligned, so the container does the aligning.)
fn rt<'a>(t: iced::widget::Text<'a>) -> iced::widget::Container<'a, Message> {
    container(t).width(Length::Fill).align_x(iced::Right)
}

const LOGO: &[u8] = include_bytes!("../assets/yorget-64.png");

/// Reverses children so a row reads right-to-left.
fn rtl(mut children: Vec<Element<'_, Message>>) -> Row<'_, Message> {
    children.reverse();
    Row::with_children(children).width(Length::Fill)
}

fn hline<'a>(c: Color) -> Element<'a, Message> {
    container(space()).width(Length::Fill).height(1).style(th::panel(c)).into()
}

fn dot<'a>(size: f32, c: Color) -> iced::widget::Container<'a, Message> {
    container(space()).width(size).height(size).style(th::rounded(c, size / 2.0))
}

fn label_right<'a>(s: &'a str, p: Palette) -> iced::widget::Container<'a, Message> {
    rt(text(s).size(12.5).color(p.text2))
}

fn field_label<'a>(s: &'a str, p: Palette) -> Element<'a, Message> {
    container(rt(text(s).size(12.5).color(p.text2))).padding(Padding { bottom: 6.0, ..Padding::ZERO }).into()
}

fn icon_button<'a>(i: Icon, p: Palette, msg: Message) -> iced::widget::Button<'a, Message> {
    button(container(icon(i, 15.0, p.text2)).center(Length::Fill)).on_press(msg).width(28).height(28).padding(0).style(th::ghost(p))
}

fn subtitle(a: &AppEntry) -> String {
    match a.kind {
        AppType::Gpu => "تشخیص خودکار NVIDIA، AMD و Intel".into(),
        AppType::Keyboard => "چیدمان Persian Layout، همراه یورگت".into(),
        AppType::Winget => {
            let ids = a.ids();
            if ids.len() > 2 {
                format!("{} بسته از winget", fa::num(ids.len()))
            } else {
                ids.join("، ")
            }
        }
        _ => a.source().to_string(),
    }
}

fn initial_status(a: &AppEntry) -> RowStatus {
    if a.kind == AppType::Local && !config::resolve_path(a.source()).is_file() {
        RowStatus { text: "فایل نصبی پیدا نشد".into(), tone: Some(Tone::Warning) }
    } else {
        RowStatus::default()
    }
}

/// Copies a chosen installer into `Installers\` (so it travels with Yorget) and
/// returns the path to store, relative when possible.
fn store_installer(path: &std::path::Path) -> (String, String) {
    let installers = config::installers_dir();
    let app_dir = config::app_dir();
    let mut path = path.to_path_buf();
    let mut note = String::new();
    if !path.starts_with(&installers) {
        let _ = std::fs::create_dir_all(&installers);
        if let Some(name) = path.file_name() {
            let dest = installers.join(name);
            if std::fs::copy(&path, &dest).is_ok() {
                path = dest;
                note = "یک نسخه از فایل در پوشه Installers کپی شد تا همراه یورگت بماند.".into();
            }
        }
    }
    let stored = match path.strip_prefix(&app_dir) {
        Ok(rel) => rel.display().to_string().replace('/', "\\"),
        Err(_) => path.display().to_string(),
    };
    (stored, note)
}

fn clock() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let local = secs as i64 + local_offset_secs();
    let s = local.rem_euclid(86_400);
    format!("{:02}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60)
}

/// Iran's offset by default; exact local time is not important for the log.
fn local_offset_secs() -> i64 {
    std::env::var("YORGET_UTC_OFFSET_MIN").ok().and_then(|v| v.parse::<i64>().ok()).map(|m| m * 60).unwrap_or(3 * 3600 + 1800)
}

pub fn delay(msg: Message, ms: u64) -> Task<Message> {
    Task::perform(async move { tokio::time::sleep(std::time::Duration::from_millis(ms)).await }, move |_| msg.clone())
}

fn save_png(path: &std::path::Path, shot: &window::Screenshot) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), shot.size.width, shot.size.height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header().map_err(|e| e.to_string())?;
    w.write_image_data(&shot.rgba).map_err(|e| e.to_string())
}
