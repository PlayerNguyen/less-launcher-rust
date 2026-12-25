//! Segmented control track and buttons.

use rune::{Color, El, Tx, el, row};

use crate::{Palette, control, motion, radius, spacing};

/// Segmented-control track.
pub fn segmented_bar(p: &Palette) -> El {
    row()
        .padding(spacing::PX)
        .gap(spacing::S0_5)
        .radius(radius::XL)
        .fill(p.field)
        .border(control::BORDER, p.line)
}

/// One segment inside [`segmented_bar`].
pub fn segment<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    label: impl Into<String>,
    active: bool,
    content: El,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    el().key(key.into())
        .role("button")
        .label(label)
        .focusable(true)
        .px(spacing::S3)
        .py(spacing::S1_5)
        .radius(radius::MD)
        .fill(if active { p.raised } else { Color::TRANSPARENT })
        .hover(p.raised)
        .motion(motion::SNAPPY)
        .on_press(on_press)
        .child(content)
}