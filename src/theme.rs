//! Yave's light palette, converted from the app's oklch tokens.

use gpui::{Hsla, rgb};

pub const TOPBAR: u32 = 0xf7f6fa;
pub const CANVAS: u32 = 0xf7f6fa;
pub const PANEL: u32 = 0xffffff;
pub const PANEL_RAISED: u32 = 0xefe7ff;
pub const BORDER: u32 = 0xe5dcf9;
pub const INK: u32 = 0x201c24;
pub const MUTED: u32 = 0x675e7a;
pub const FAINT: u32 = 0x8b8399;
pub const ACID: u32 = 0x6e6ba8;
pub const ACID_SOFT: u32 = 0xdcd6f2;
pub const ORANGE: u32 = 0xd7bd52;
pub const VIDEO: u32 = 0xe89a45;
pub const AUDIO: u32 = 0xd46887;
pub const IMAGE: u32 = 0x9b88c8;
pub const TEXT: u32 = 0xd6c56a;
pub const PLAYHEAD: u32 = 0xe64343;
pub const DANGER: u32 = 0xcf3f3b;
pub const SHELL: u32 = 0xf1ebfd;

pub fn bg() -> Hsla {
    rgb(CANVAS).into()
}

pub fn panel() -> Hsla {
    rgb(PANEL).into()
}

pub fn border() -> Hsla {
    rgb(BORDER).into()
}

pub fn ink() -> Hsla {
    rgb(INK).into()
}

pub fn muted() -> Hsla {
    rgb(MUTED).into()
}

pub fn faint() -> Hsla {
    rgb(FAINT).into()
}

pub fn acid() -> Hsla {
    rgb(ACID).into()
}

pub fn white() -> Hsla {
    rgb(0xffffff).into()
}

pub fn alpha(color: u32, opacity: f32) -> Hsla {
    let color: Hsla = rgb(color).into();
    color.opacity(opacity)
}
