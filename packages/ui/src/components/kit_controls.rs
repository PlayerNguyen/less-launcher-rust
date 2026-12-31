//! Themed rune-kit switch and slider wrappers.

use rune::{El, Tx};

use crate::Palette;

/// Themed rune-kit switch.
///
/// # Arguments
///
/// * `p` - Theme palette used to build the rune-kit theme.
/// * `value` - Current on/off state of the switch.
/// * `label` - Accessibility label (visually hidden).
/// * `on_toggle` - Callback invoked when toggled.
///
/// # Returns
///
/// A themed rune-kit switch element.
///
/// # Examples
///
/// ```rust,ignore
/// let el = switch(&palette, state.enabled, "Enable feature", |s: &mut State, _tx| s.enabled = !s.enabled);
/// ```
pub fn switch<S: 'static>(
    p: &Palette,
    value: bool,
    label: impl Into<String>,
    on_toggle: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let kit = crate::themed_kit(p);
    rune_kit::Switch::new(value)
        .label(label)
        .hide_label()
        .on_toggle_tx(on_toggle)
        .build(&kit)
}

/// Themed rune-kit slider.
///
/// # Arguments
///
/// * `p` - Theme palette used to build the rune-kit theme.
/// * `key` - Stable element key for the slider.
/// * `value` - Current slider value.
/// * `range` - Inclusive minimum/maximum bounds.
/// * `step` - Snap increment for changes.
/// * `label` - Accessibility label (visually hidden).
/// * `value_text` - Formatted value text shown beside the slider.
/// * `on_change` - Callback receiving the new value and whether the drag ended.
///
/// # Returns
///
/// A themed rune-kit slider element.
///
/// # Examples
///
/// ```rust,ignore
/// let el = slider(&palette, "ram", 4.0, 1.0..=16.0, 1.0, "Memory", "4 GB".into(), |s: &mut State, value, _done| s.ram = value);
/// ```
pub fn slider<S: 'static>(
    p: &Palette,
    key: impl Into<String>,
    value: f32,
    range: std::ops::RangeInclusive<f32>,
    step: f32,
    label: impl Into<String>,
    value_text: String,
    on_change: impl Fn(&mut S, f32, bool) + 'static,
) -> El {
    let kit = crate::themed_kit(p);
    rune_kit::Slider::new(key, value)
        .range(range)
        .step(step)
        .fill()
        .label(label)
        .hide_label()
        .value_text(value_text)
        .on_change(on_change)
        .build(&kit)
}