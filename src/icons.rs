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
