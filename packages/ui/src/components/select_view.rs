//! Styled select trigger and dropdown overlay rendering.

use rune::{Align, Color, El, ScrollSpec, Side, Tx, col, el, row, text};

use crate::{Icon, Palette, control, elevation, icon, motion, radius, spacing, text_style};

use super::SelectSpec;

/// Styled select trigger matching the launcher's field/dropdown look.
pub fn select_trigger<S: 'static>(
    p: &Palette,
    spec: &SelectSpec,
    on_toggle: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let current = spec.current.as_deref().unwrap_or_default();
    let current_label = spec.current_label();
    let mut trigger = row()
        .key(spec.trigger_key.clone())
        .role("button")
        .label(spec.label.clone())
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
            if spec.open { p.accent_bright } else { p.line },
        )
        .hover(p.raised)
        .press(p.raised_2)
        .motion(motion::SNAPPY)
        .on_press(on_toggle)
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
        )
        .child(icon(Icon::ChevronDown, 14.0, p.faint));
    if let Some(width) = spec.trigger_width {
        trigger = trigger.w(width);
    }
    trigger
}

/// Scrim + anchored dropdown menu overlays for an open [`SelectSpec`].
pub fn select_overlays<S: 'static>(
    p: &Palette,
    spec: &SelectSpec,
    on_close: impl Fn(&mut S, &mut Tx) + 'static + Clone,
    on_choose: impl Fn(&mut S, &str, &mut Tx) + 'static + Clone,
) -> Vec<El> {
    if !spec.open || spec.options.is_empty() {
        return Vec::new();
    }
    let close_scrim = on_close.clone();
    let close_menu = on_close;
    let scrim = el()
        .key(spec.scrim_key.clone())
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .on_press(close_scrim);
    let current = spec.current.as_deref().unwrap_or_default();
    let menu_width = spec.menu_width.or(spec.trigger_width).unwrap_or(260.0);
    let mut menu = col()
        .key(spec.menu_key.clone())
        .role("listbox")
        .label(spec.label.clone())
        .w(menu_width)
        .max_h(226.0)
        .min_h(0.0)
        .padding(spacing::S1)
        .gap(spacing::PX)
        .radius(radius::XL)
        .fill(p.card)
        .border(control::BORDER, p.line)
        .shadow(
            elevation::SHADOW_LG_Y,
            elevation::SHADOW_LG_BLUR,
            Color::BLACK.alpha(elevation::TOAST_ALPHA),
        )
        .anchored(
            spec.trigger_key.clone(),
            Side::Bottom,
            Align::Start,
            spacing::S1_5,
        )
        .scroll(ScrollSpec::default())
        .transition(super::dropdown_transition())
        .on_escape(close_menu);
    for option in &spec.options {
        let selected = option.value == current;
        let prefix = spec.option_key_prefix.clone();
        let option_key = format!("{}-option-{}", spec.option_key_prefix, option.value);
        let value = option.value.clone();
        let choose = on_choose.clone();
        menu = menu.child(
            row()
                .key(option_key)
                .role("button")
                .label(option.label.clone())
                .focusable(true)
                .w_full()
                .h(control::BUTTON_SM)
                .px(spacing::S2_5)
                .center_y()
                .justify_between()
                .gap(spacing::S2)
                .radius(radius::MD)
                .fill(if selected {
                    p.raised
                } else {
                    Color::TRANSPARENT
                })
                .hover(p.card_hover)
                .press(p.raised_2)
                .on_press(move |s: &mut S, tx: &mut Tx| {
                    choose(s, &value, tx);
                    let _ = &prefix;
                })
                .child(
                    text(option.label.clone())
                        .font(text_style::SM_MED)
                        .color(if selected { p.accent_bright } else { p.text })
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .children(selected.then(|| icon(Icon::Check, 14.0, p.accent_bright))),
        );
    }
    vec![scrim, menu]
}