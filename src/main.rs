//! Yorget: install your saved list of Windows programs after a fresh install.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod config;
mod fa;
mod gpu;
mod icons;
mod installer;
mod keyboard;
mod theme;
mod winget_table;

use app::{App, Message, Shot};
use iced::{Size, Task};

fn main() -> iced::Result {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--install-keyboard") {
        // Used by CI: install the Persian Layout without the window.
        // Exit code 0 = installed or already installed, 1 = failed, 2 = not in this build.
        if !keyboard::available() {
            std::process::exit(2);
        }
        let log = |s: String| eprintln!("{s}");
        let code = match keyboard::install(&log) {
            installer::Outcome::Success | installer::Outcome::AlreadyInstalled => 0,
            _ => 1,
        };
        std::process::exit(code);
    }
    let shot_dir = args.iter().position(|a| a == "--screenshot").map(|i| {
        std::path::PathBuf::from(args.get(i + 1).cloned().unwrap_or_else(|| "screenshots".into()))
    });
    let shooting = shot_dir.is_some();

    let boot = move || -> (App, Task<Message>) {
        match &shot_dir {
            Some(dir) => {
                let _ = std::fs::create_dir_all(dir);
                let mut app = App::with(config::defaults(), false, true);
                app.shot = Some(Shot { dir: dir.clone(), step: 0 });
                app.shot_state(0);
                (app, app::delay(Message::ShotCapture, 1500))
            }
            None => App::new(theme::system_prefers_dark()),
        }
    };

    let icon = iced::window::icon::from_file_data(include_bytes!("../assets/yorget-64.png"), None).ok();

    iced::application(boot, App::update, App::view)
        .title("یورگت")
        .theme(App::theme)
        .subscription(App::subscription)
        .font(theme::FONT_REGULAR_BYTES)
        .font(theme::FONT_MEDIUM_BYTES)
        .font(theme::FONT_SEMIBOLD_BYTES)
        .default_font(theme::FONT)
        .window(iced::window::Settings {
            size: Size::new(1120.0, 740.0),
            min_size: Some(Size::new(860.0, 560.0)),
            icon,
            exit_on_close_request: false,
            ..Default::default()
        })
        .centered()
        .scale_factor(move |_| if shooting { 2.0 } else { 1.0 })
        .run()
}
