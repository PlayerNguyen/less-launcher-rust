//! Launcher logo mark.

use less_ui::{Icon, Palette, icon};
use rune::{El, el};

pub fn logo_mark(p: &Palette, size: f32) -> El {
    el().size(size, size)
        .radius(size * 0.24)
        .fill(p.accent)
        .center()
        .child(icon(Icon::Box, size * 0.62, p.accent_ink))
}
