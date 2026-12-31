//! Styled select trigger and reusable trigger shell.

use rune::{El, Tx, row, text};

use crate::{Icon, Palette, control, icon, motion, radius, spacing, text_style};

use super::SelectSpec;

/// Shared row styling for a select-like field trigger.
///
/// # Arguments
///
/// * `p` - Theme palette supplying field fill, border and hover colors.
/// * `key` - Stable element key.
/// * `label` - Accessibility label for the trigger.
/// * `open` - Whether the dropdown is open, highlighting the border.
/// * `on_press` - Callback invoked when the trigger is pressed.
///
/// # Returns
///
/// An empty clickable row styled as a select field trigger.
///
/// # Examples
///
/// ```rust,ignore
/// let shell = select_shell(&palette, "version-trigger", "Version", false, on_toggle);
/// ```
pub fn select_shell<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    label: impl Into<String>,
    open: bool,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    row()
        .key(key.into())
        .role("button")
        .label(label.into())
        .focusable(true)
        .w_full()
        .h(control::FIELD)
        .px(spacing::S3)
        .center_y()
        .justify_between()
        .gap(spacing::S2)
        .radius(radius::LG)
        .fill(p.field)
        .border(
            control::BORDER,
            if open { p.accent_bright } else { p.line },
        )
        .hover(p.raised)
        .press(p.raised_2)
        .motion(motion::SNAPPY)
        .on_press(on_press)
}

/// Styled select trigger matching the launcher's field/dropdown look.
///
/// # Arguments
///
/// * `p` - Theme palette supplying trigger, text and badge colors.
/// * `spec` - Select specification describing the current value and labels.
/// * `on_toggle` - Callback invoked to open or close the menu.
///
/// # Returns
///
/// A complete trigger element showing the current label/placeholder, optional tag and chevron.
///
/// # Examples
///
/// ```rust,ignore
/// let trigger = select_trigger(&palette, &spec, |s: &mut State, _tx| s.toggle_version_menu());
/// ```
pub fn select_trigger<S: 'static>(
    p: &Palette,
    spec: &SelectSpec,
    on_toggle: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let current = spec.current.as_deref().unwrap_or_default();
    let current_label = spec.current_label();
    let mut trigger = select_shell(
        p,
        spec.trigger_key.clone(),
        spec.label.clone(),
        spec.open,
        on_toggle,
    )
    .child(
        text(if current_label.is_empty() {
            spec.placeholder.clone()
        } else {
            current_label
        })
        .font(text_style::INPUT)
        .color(if current.is_empty() { p.faint } else { p.text })
        .grow(1.0)
        .min_w(0.0)
        .truncate(),
    );
    if let Some(tag) = spec.current_tag() {
        trigger = trigger.child(super::badge(
            p,
            tag,
            p.accent_bright,
            p.accent_soft,
            p.accent_line,
        ));
    }
    trigger = trigger.child(icon(Icon::ChevronDown, 14.0, p.faint));
    if let Some(width) = spec.trigger_width {
        trigger = trigger.w(width);
    }
    trigger
}
