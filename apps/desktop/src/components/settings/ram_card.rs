//! RAM allocation card.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{Palette, card, slider, spacing};
use rune::{El, col, row, text};

use super::layout::card_heading;
use crate::state::LessState;

/// Builds the RAM allocation card, showing a slider or a no-instance placeholder.
///
/// # Arguments
///
/// * `p` - Resolved color palette for the active theme.
/// * `lang` - Active UI language used to localize labels and hints.
/// * `ram_value` - Selected RAM in gigabytes, or `None` when no instance is available.
///
/// # Returns
///
/// A card containing the RAM slider when a value is present, otherwise a card with a no-instance
/// message.
///
/// # Examples
///
/// ```rust,ignore
/// let card = ram_card(&p, state.lang, Some(4));
/// ```
pub(super) fn ram_card(p: &Palette, lang: Lang, ram_value: Option<u8>) -> El {
    match ram_value {
        Some(ram_value) => ram_slider_card(
            p,
            lang,
            "settings-ram",
            "ram-slider",
            i18n::tr(lang, Key::SettingsRamTitle),
            i18n::tr(lang, Key::SettingsRamHint),
            ram_value,
            |s: &mut LessState, v| s.set_ram(v),
        ),
        None => card(p).key("settings-ram").w_full().child(
            col()
                .w_full()
                .px(spacing::S4)
                .py(spacing::S4)
                .gap(spacing::S1)
                .child(
                    text(i18n::tr(lang, Key::SettingsRamTitle))
                        .font(text_style::BASE_SEMIBOLD)
                        .color(p.text_strong),
                )
                .child(
                    text(i18n::tr(lang, Key::SettingsNoInstance))
                        .font(text_style::SM)
                        .color(p.muted),
                ),
        ),
    }
}

/// Builds a RAM allocation card with a slider, current value and min/recommended/max labels.
///
/// # Arguments
///
/// * `p` - Resolved color palette for the active theme.
/// * `lang` - Active UI language used to localize labels.
/// * `card_key` - Stable element key for the card container.
/// * `slider_key` - Stable element key for the slider control.
/// * `title` - Card heading text.
/// * `hint` - Supporting description shown under the heading.
/// * `ram_value` - Current RAM allocation in gigabytes.
/// * `on_change` - Callback invoked with the new RAM value when the slider moves.
///
/// # Returns
///
/// A full-width card element containing the header row, slider and scale labels.
///
/// # Examples
///
/// ```rust,ignore
/// let card = ram_slider_card(
///     &p,
///     state.lang,
///     "settings-ram",
///     "ram-slider",
///     "Memory",
///     "Allocated RAM",
///     4,
///     |s, v| s.set_ram(v),
/// );
/// ```
pub(super) fn ram_slider_card(
    p: &Palette,
    lang: Lang,
    card_key: &'static str,
    slider_key: &'static str,
    title: &str,
    hint: &str,
    ram_value: u8,
    on_change: fn(&mut LessState, f32),
) -> El {
    let ram_slider = slider(
        p,
        slider_key,
        ram_value as f32,
        less_core::MIN_RAM_GB as f32..=less_core::MAX_RAM_GB as f32,
        1.0,
        title,
        format!("{ram_value} GB"),
        move |s: &mut LessState, v, _| on_change(s, v),
    );
    card(p).key(card_key).w_full().child(
        col()
            .w_full()
            .px(spacing::S4)
            .pt(spacing::S4)
            .pb(spacing::S3_5)
            .gap(spacing::S3)
            .child(
                row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(spacing::S3)
                    .child(card_heading(p, title, hint))
                    .child(
                        row()
                            .center_y()
                            .gap(spacing::S1)
                            .child(
                                text(format!("{ram_value}"))
                                    .font(text_style::NUMERIC)
                                    .color(p.text_strong),
                            )
                            .child(text("GB").font(text_style::SM_MED).color(p.muted)),
                    ),
            )
            .child(ram_slider)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .child(
                        text(format!("{} GB", less_core::MIN_RAM_GB))
                            .font(text_style::CAPTION)
                            .color(p.faint),
                    )
                    .child(
                        text(i18n::tf(
                            lang,
                            Key::SettingsRamRecommended,
                            &[("gb", &less_core::DEFAULT_RAM_GB.to_string())],
                        ))
                        .font(text_style::CAPTION)
                        .color(p.faint),
                    )
                    .child(
                        text(format!("{} GB", less_core::MAX_RAM_GB))
                            .font(text_style::CAPTION)
                            .color(p.faint),
                    ),
            ),
    )
}
