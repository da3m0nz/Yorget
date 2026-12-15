//! Design tokens (light / dark) and widget styles.
//!
//! Calm and near-monochrome: color only carries meaning (status dots, focus).

use iced::widget::{button, container, scrollable, text_input};
use iced::{border, font, Background, Border, Color, Font, Shadow, Theme};

pub const FONT: Font = Font::with_name("Vazirmatn");
pub const MEDIUM: Font = Font { weight: font::Weight::Medium, ..FONT };
pub const SEMIBOLD: Font = Font { weight: font::Weight::Semibold, ..FONT };
pub const MONO: Font = Font::MONOSPACE;

pub const FONT_REGULAR_BYTES: &[u8] = include_bytes!("../assets/fonts/Vazirmatn-Regular.ttf");
pub const FONT_MEDIUM_BYTES: &[u8] = include_bytes!("../assets/fonts/Vazirmatn-Medium.ttf");
pub const FONT_SEMIBOLD_BYTES: &[u8] = include_bytes!("../assets/fonts/Vazirmatn-SemiBold.ttf");

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color,
    pub bg_subtle: Color,
    pub hover: Color,
    pub pressed: Color,
    pub chip: Color,
    pub text: Color,
    pub text_nav: Color,
    pub text2: Color,
    pub text3: Color,
    pub border: Color,
    pub hairline: Color,
    pub check_border: Color,
    pub primary: Color,
    pub primary_hover: Color,
    pub primary_text: Color,
    pub accent: Color,
    pub danger: Color,
    pub success: Color,
    pub warning: Color,
    pub overlay: Color,
}

fn hex(s: &str) -> Color {
    let s = s.trim_start_matches('#');
    let v = u32::from_str_radix(s, 16).expect("valid color");
    Color::from_rgb8((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn alpha(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

impl Palette {
    pub fn light() -> Self {
        Self {
            dark: false,
            bg: hex("#ffffff"),
            bg_subtle: hex("#f9fafb"),
            hover: hex("#f5f5f5"),
            pressed: hex("#ebebeb"),
            chip: alpha(hex("#0a0a0a"), 0.045),
            text: hex("#0a0a0a"),
            text_nav: alpha(hex("#0a0a0a"), 0.85),
            text2: hex("#737373"),
            text3: hex("#a3a3a3"),
            border: hex("#e5e5e5"),
            hairline: hex("#eeeff1"),
            check_border: hex("#d4d4d4"),
            primary: hex("#0a0a0a"),
            primary_hover: hex("#262626"),
            primary_text: hex("#ffffff"),
            accent: hex("#7c5ce0"),
            danger: hex("#e40014"),
            success: hex("#11c27b"),
            warning: hex("#fd9039"),
            overlay: alpha(hex("#000000"), 0.35),
        }
    }

    pub fn dark() -> Self {
        Self {
            dark: true,
            bg: hex("#111111"),
            bg_subtle: hex("#0a0a0a"),
            hover: hex("#1a1a1a"),
            pressed: hex("#242424"),
            chip: alpha(hex("#fafafa"), 0.07),
            text: hex("#fafafa"),
            text_nav: alpha(hex("#fafafa"), 0.85),
            text2: hex("#a3a3a3"),
            text3: hex("#737373"),
            border: hex("#262626"),
            hairline: hex("#1f1f1f"),
            check_border: hex("#404040"),
            primary: hex("#fafafa"),
            primary_hover: hex("#e5e5e5"),
            primary_text: hex("#0a0a0a"),
            accent: hex("#ad91ff"),
            danger: hex("#ff4d5b"),
            success: hex("#2bd08f"),
            warning: hex("#fd9f55"),
            overlay: alpha(hex("#000000"), 0.55),
        }
    }

    pub fn iced_theme(&self) -> Theme {
        if self.dark {
            Theme::Dark
        } else {
            Theme::Light
        }
    }
}

/// Follows the Windows "app mode" setting (light / dark).
pub fn system_prefers_dark() -> bool {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_CURRENT_USER;
        use winreg::RegKey;
        if let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize") {
            if let Ok(v) = k.get_value::<u32, _>("AppsUseLightTheme") {
                return v == 0;
            }
        }
        false
    }
    #[cfg(not(windows))]
    {
        std::env::var("YORGET_DARK").map(|v| v == "1").unwrap_or(false)
    }
}

// ------------------------------------------------------------------ helpers

pub fn radius(r: f32) -> Border {
    Border { radius: r.into(), ..Border::default() }
}

fn bordered(color: Color, r: f32) -> Border {
    Border { color, width: 1.0, radius: r.into() }
}

fn btn(bg: Option<Color>, fg: Color, b: Border) -> button::Style {
    button::Style {
        background: bg.map(Background::Color),
        text_color: fg,
        border: b,
        shadow: Shadow::default(),
        snap: true,
    }
}

// ------------------------------------------------------------------ containers

pub fn panel(bg: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style { background: Some(bg.into()), ..Default::default() }
}

pub fn rounded(bg: Color, r: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style { background: Some(bg.into()), border: radius(r), ..Default::default() }
}

pub fn card(p: Palette, r: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(p.bg.into()),
        border: bordered(p.border, r),
        shadow: Shadow { color: alpha(Color::BLACK, if p.dark { 0.5 } else { 0.08 }), offset: iced::Vector::new(0.0, 8.0), blur_radius: 32.0 },
        ..Default::default()
    }
}

pub fn outlined(p: Palette, r: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style { border: bordered(p.border, r), ..Default::default() }
}

// ------------------------------------------------------------------ buttons

pub fn primary(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, s| match s {
        button::Status::Hovered => btn(Some(p.primary_hover), p.primary_text, radius(10.0)),
        button::Status::Disabled => btn(Some(alpha(p.primary, 0.35)), p.primary_text, radius(10.0)),
        _ => btn(Some(p.primary), p.primary_text, radius(10.0)),
    }
}

pub fn secondary(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, s| match s {
        button::Status::Hovered => btn(Some(p.hover), p.text, bordered(p.border, 8.0)),
        button::Status::Pressed => btn(Some(p.pressed), p.text, bordered(p.border, 8.0)),
        button::Status::Disabled => btn(Some(p.bg), alpha(p.text, 0.4), bordered(p.border, 8.0)),
        _ => btn(Some(p.bg), p.text, bordered(p.border, 8.0)),
    }
}

pub fn ghost(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, s| match s {
        button::Status::Hovered => btn(Some(p.hover), p.text, radius(8.0)),
        button::Status::Pressed => btn(Some(p.pressed), p.text, radius(8.0)),
        button::Status::Disabled => btn(None, alpha(p.text2, 0.5), radius(8.0)),
        _ => btn(None, p.text2, radius(8.0)),
    }
}

pub fn nav(p: Palette, selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, s| {
        let bg = match (selected, s) {
            (true, _) => Some(p.pressed),
            (false, button::Status::Hovered) => Some(p.hover),
            (false, button::Status::Pressed) => Some(p.pressed),
            _ => None,
        };
        btn(bg, p.text_nav, radius(8.0))
    }
}

pub fn row_style(p: Palette, hovered: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, s| {
        let bg = match s {
            button::Status::Pressed => Some(p.pressed),
            button::Status::Hovered => Some(p.hover),
            _ if hovered => Some(p.hover),
            _ => None,
        };
        btn(bg, p.text, radius(10.0))
    }
}

pub fn chip(p: Palette, selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, s| {
        if selected {
            btn(Some(p.bg), p.text, bordered(p.check_border, 8.0))
        } else {
            let bg = if s == button::Status::Hovered { p.pressed } else { p.chip };
            btn(Some(bg), p.text_nav, radius(8.0))
        }
    }
}

pub fn result_item(p: Palette, selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, s| {
        let bg = match (selected, s) {
            (true, _) => Some(p.pressed),
            (_, button::Status::Hovered) => Some(p.hover),
            _ => None,
        };
        btn(bg, p.text, radius(8.0))
    }
}

/// Checkbox face (drawn by us so it matches the rest).
pub fn check_box(p: Palette, checked: bool, hovered: bool) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        if checked {
            container::Style { background: Some(p.primary.into()), border: radius(5.0), ..Default::default() }
        } else {
            container::Style {
                background: Some(p.bg.into()),
                border: Border { color: if hovered { p.text2 } else { p.check_border }, width: 1.5, radius: 5.0.into() },
                ..Default::default()
            }
        }
    }
}

// ------------------------------------------------------------------ inputs

pub fn input(p: Palette, invalid: bool) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_, s| {
        let border_color = if invalid {
            p.danger
        } else {
            match s {
                text_input::Status::Focused { .. } => p.accent,
                text_input::Status::Hovered => p.check_border,
                _ => p.border,
            }
        };
        text_input::Style {
            background: p.bg.into(),
            border: bordered(border_color, 8.0),
            icon: p.text3,
            placeholder: p.text3,
            value: p.text,
            selection: alpha(p.accent, 0.3),
        }
    }
}

pub fn search_input(p: Palette) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_, s| text_input::Style {
        background: p.chip.into(),
        border: match s {
            text_input::Status::Focused { .. } => bordered(p.accent, 8.0),
            _ => radius(8.0),
        },
        icon: p.text3,
        placeholder: p.text3,
        value: p.text,
        selection: alpha(p.accent, 0.3),
    }
}

// ------------------------------------------------------------------ scrollbars

pub fn thin_scroll(p: Palette) -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style {
    move |theme, s| {
        let mut st = scrollable::default(theme, s);
        let hovered = matches!(s, scrollable::Status::Hovered { .. } | scrollable::Status::Dragged { .. });
        let rail = scrollable::Rail {
            background: None,
            border: border::rounded(3),
            scroller: scrollable::Scroller {
                background: (if hovered { p.text3 } else { p.pressed }).into(),
                border: border::rounded(3),
            },
        };
        st.container = container::Style::default();
        st.vertical_rail = rail;
        st.horizontal_rail = rail;
        st
    }
}
