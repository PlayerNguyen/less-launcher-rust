//! RAM allocation card.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{Palette, card, slider, spacing};
use rune::{El, col, row, text};

use crate::state::LessState;

pub(super) fn ram_card(p: &Palette, lang: Lang, ram_value: Option<u8>) -> El {
    let ram_card = if let Some(ram_value) = ram_value {
        let ram_slider = slider(
            p,
            "ram-slider",
            ram_value as f32,
            less_core::MIN_RAM_GB as f32..=less_core::MAX_RAM_GB as f32,
            1.0,
            i18n::tr(lang, Key::SettingsRamTitle),
            format!("{ram_value} GB"),
            |s: &mut LessState, v, _| s.set_ram(v),
        );
        card(p).key("settings-ram").w_full().child(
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
                        .child(
                            col()
                                .gap(spacing::S1)
                                .child(
                                    text(i18n::tr(lang, Key::SettingsRamTitle))
                                        .font(text_style::BASE_SEMIBOLD)
                                        .color(p.text_strong),
                                )
                                .child(
                                    text(i18n::tr(lang, Key::SettingsRamHint))
                                        .font(text_style::SM)
                                        .color(p.muted),
                                ),
                        )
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
    } else {
        card(p).key("settings-ram").w_full().child(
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
        )
    };
    ram_card
}
