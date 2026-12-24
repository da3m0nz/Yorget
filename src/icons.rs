//! Lucide line icons (ISC license, lucide.dev), embedded as SVG.

use iced::widget::svg::{self, Svg};
use iced::{Color, Length};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    Package,
    FileBox,
    Link,
    Terminal,
    Monitor,
    Folder,
    FolderOpen,
    Grid,
    Plus,
    Search,
    Pencil,
    Trash,
    Check,
    Download,
    Keyboard,
    Cpu,
    Layers,
    Globe,
    CloudDownload,
    Message,
    FileText,
    Clapperboard,
    Image,
    Wrench,
    Shield,
    Gamepad,
    Code,
}

impl Icon {
    fn bytes(self) -> &'static [u8] {
        match self {
            Icon::Package => include_bytes!("../assets/icons/package.svg"),
            Icon::FileBox => include_bytes!("../assets/icons/file-box.svg"),
            Icon::Link => include_bytes!("../assets/icons/link.svg"),
            Icon::Terminal => include_bytes!("../assets/icons/square-terminal.svg"),
            Icon::Monitor => include_bytes!("../assets/icons/monitor.svg"),
            Icon::Folder => include_bytes!("../assets/icons/folder.svg"),
            Icon::FolderOpen => include_bytes!("../assets/icons/folder-open.svg"),
            Icon::Grid => include_bytes!("../assets/icons/layout-grid.svg"),
            Icon::Plus => include_bytes!("../assets/icons/plus.svg"),
            Icon::Search => include_bytes!("../assets/icons/search.svg"),
            Icon::Pencil => include_bytes!("../assets/icons/pencil.svg"),
            Icon::Trash => include_bytes!("../assets/icons/trash-2.svg"),
            Icon::Check => include_bytes!("../assets/icons/check.svg"),
            Icon::Download => include_bytes!("../assets/icons/download.svg"),
            Icon::Keyboard => include_bytes!("../assets/icons/keyboard.svg"),
            Icon::Cpu => include_bytes!("../assets/icons/cpu.svg"),
            Icon::Layers => include_bytes!("../assets/icons/layers.svg"),
            Icon::Globe => include_bytes!("../assets/icons/globe.svg"),
            Icon::CloudDownload => include_bytes!("../assets/icons/cloud-download.svg"),
            Icon::Message => include_bytes!("../assets/icons/message-circle.svg"),
            Icon::FileText => include_bytes!("../assets/icons/file-text.svg"),
            Icon::Clapperboard => include_bytes!("../assets/icons/clapperboard.svg"),
            Icon::Image => include_bytes!("../assets/icons/image.svg"),
            Icon::Wrench => include_bytes!("../assets/icons/wrench.svg"),
            Icon::Shield => include_bytes!("../assets/icons/shield-check.svg"),
            Icon::Gamepad => include_bytes!("../assets/icons/gamepad-2.svg"),
            Icon::Code => include_bytes!("../assets/icons/code-xml.svg"),
        }
    }

    fn handle(self) -> svg::Handle {
        use std::collections::HashMap;
        use std::sync::{Mutex, OnceLock};
        static CACHE: OnceLock<Mutex<HashMap<Icon, svg::Handle>>> = OnceLock::new();
        let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        cache
            .lock()
            .unwrap()
            .entry(self)
            .or_insert_with(|| svg::Handle::from_memory(self.bytes()))
            .clone()
    }
}

/// An icon of `size` px drawn in `color`.
pub fn icon<'a>(i: Icon, size: f32, color: Color) -> Svg<'a> {
    Svg::new(i.handle())
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_, _| svg::Style { color: Some(color) })
}

/// Icon for a category, picked by words in its name; folder when nothing matches.
pub fn category_icon(category: &str) -> Icon {
    let name = crate::config::strip_number(category).to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
    if has(&["درایور", "driver"]) {
        Icon::Cpu
    } else if has(&["نیاز", "runtime"]) {
        Icon::Layers
    } else if has(&["مرورگر", "browser"]) {
        Icon::Globe
    } else if has(&["اینترنت", "دانلود", "internet", "download"]) {
        Icon::CloudDownload
    } else if has(&["پیام", "تماس", "چت", "message", "chat"]) {
        Icon::Message
    } else if has(&["اسناد", "سند", "آفیس", "office", "document"]) {
        Icon::FileText
    } else if has(&["چندرسانه", "فیلم", "ویدیو", "موزیک", "موسیقی", "media", "video", "music"]) {
        Icon::Clapperboard
    } else if has(&["عکس", "تصویر", "طراحی", "گرافیک", "image", "photo", "design"]) {
        Icon::Image
    } else if has(&["ابزار", "tool", "utilit"]) {
        Icon::Wrench
    } else if has(&["امنیت", "آنتی", "security"]) {
        Icon::Shield
    } else if has(&["بازی", "game"]) {
        Icon::Gamepad
    } else if has(&["برنامه‌نویسی", "برنامه نویسی", "توسعه", "dev", "code"]) {
        Icon::Code
    } else {
        Icon::Folder
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_default_category_has_its_own_icon() {
        let cats = crate::config::categories(&crate::config::defaults());
        let icons: Vec<Icon> = cats.iter().map(|c| category_icon(c)).collect();
        assert!(!icons.contains(&Icon::Folder), "{cats:?}");
        let mut unique = icons.clone();
        unique.sort_by_key(|i| *i as u8);
        unique.dedup();
        assert_eq!(unique.len(), icons.len());
        assert_eq!(category_icon("۳. مرورگر و اینترنت"), Icon::Globe);
        assert_eq!(category_icon("کارهای من"), Icon::Folder);
    }
}
