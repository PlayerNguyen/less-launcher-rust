//! Shared game window resolution settings card.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::{Palette, spacing};
use rune::{El, TextEdit, row};

use super::layout::{res_field, stacked_card};

pub(super) fn resolution_card<S: 'static>(
    p: &Palette,
    lang: Lang,
    card_key: &'static str,
    title: &str,
    hint: &str,
    width: &TextEdit,
    height: &TextEdit,
    width_key: &'static str,
    height_key: &'static str,
    width_lens: for<'a> fn(&'a mut S) -> &'a mut TextEdit,
    height_lens: for<'a> fn(&'a mut S) -> &'a mut TextEdit,
) -> El {
    stacked_card(
        p,
        card_key,
        title,
        hint,
        row()
            .gap(spacing::S3_5)
            .child(res_field(
                p,
                width,
                width_key,
                i18n::tr(lang, Key::SettingsWidth),
                "1280",
                width_lens,
            ))
            .child(res_field(
                p,
                height,
                height_key,
                i18n::tr(lang, Key::SettingsHeight),
                "720",
                height_lens,
            )),
    )
}
