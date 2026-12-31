//! Anchored dropdown menu overlay for selects.

use rune::{Align, Color, El, ScrollSpec, Side, Tx, col, el, row, text};

use crate::{Icon, Palette, control, elevation, icon, radius, spacing, text_style};

use super::SelectSpec;

/// Scrim + anchored dropdown menu overlays for an open [`SelectSpec`].
///
/// # Arguments
///
/// * `p` - Theme palette supplying menu surfaces, borders and colors.
/// * `spec` - Select state, options, current value and anchor key.
/// * `on_close` - Callback invoked when the scrim or Escape closes the menu.
/// * `on_choose` - Callback invoked with the chosen option value.
///
/// # Returns
///
/// A vector containing the scrim and anchored menu elements, or an empty vector when closed or
/// without options.
///
/// # Examples
///
/// ```rust,ignore
/// let overlays = select_overlays(&palette, &spec, |s: &mut State, _tx| s.close(), |s: &mut State, value, _tx| s.choose(value));
/// ```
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
            p.shadow,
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
                })
                .child(
                    text(option.label.clone())
                        .font(text_style::SM_MED)
                        .color(if selected { p.accent_bright } else { p.text })
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate(),
                )
                .children(option.tag.as_ref().map(|tag| {
                    super::badge(
                        p,
                        tag.clone(),
                        p.accent_bright,
                        p.accent_soft,
                        p.accent_line,
                    )
                }))
                .children(selected.then(|| icon(Icon::Check, 14.0, p.accent_bright))),
        );
    }
    vec![scrim, menu]
}
