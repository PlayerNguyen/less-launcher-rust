//! Segmented control track and buttons.

use rune::{Color, El, Tx, el, row};

use crate::{Palette, control, motion, radius, spacing};

/// Segmented-control track.
///
/// # Arguments
///
/// * `p` - Theme palette supplying field fill and border colors.
///
/// # Returns
///
/// A rounded horizontal track row that holds [`segment`] children.
///
/// # Examples
///
/// ```rust,ignore
/// let bar = segmented_bar(&palette).child(segment_one);
/// ```
pub fn segmented_bar(p: &Palette) -> El {
    row()
        .padding(spacing::PX)
        .gap(spacing::S0_5)
        .radius(radius::XL)
        .fill(p.field)
        .border(control::BORDER, p.line)
}

/// One segment inside [`segmented_bar`].
///
/// # Arguments
///
/// * `p` - Theme palette supplying raised fill and hover colors.
/// * `key` - Stable element key.
/// * `label` - Accessibility label for the segment.
/// * `active` - Whether this segment is currently selected.
/// * `content` - Child element rendered inside the segment.
/// * `on_press` - Callback invoked when pressed.
///
/// # Returns
///
/// A clickable segment button with active and hover styling.
///
/// # Examples
///
/// ```rust,ignore
/// let el = segment(&palette, "tab-general", "General", true, text("General"), |s: &mut State, _tx| s.select_tab(0));
/// ```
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