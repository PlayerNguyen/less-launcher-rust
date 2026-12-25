//! Themed rune-kit switch and slider wrappers.

use rune::{El, Tx};

use crate::Palette;

/// Themed rune-kit switch.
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