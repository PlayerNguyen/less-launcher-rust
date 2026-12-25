//! Display resolution settings card.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{Palette, card, spacing};
use rune::{El, col, row, text};

use super::layout::res_field;
use crate::state::LessState;

pub(super) fn display_card(s: &LessState, p: &Palette, lang: Lang) -> El {
    let display_card = card(p).key("settings-resolution").w_full().child(
        col()
            .w_full()
            .px(spacing::S4)
            .py(spacing::S4)
            .gap(spacing::S2_5)
            .child(
                col()
                    .gap(spacing::S1)
                    .child(
                        text(i18n::tr(lang, Key::SettingsWindowSize))
                            .font(text_style::BASE_SEMIBOLD)
                            .color(p.text_strong),
                    )
                    .child(
                        text(i18n::tr(lang, Key::SettingsWindowSizeHint))
                            .font(text_style::SM)
                            .color(p.muted),
                    ),
            )
            .child(
                row()
                    .gap(spacing::S3_5)
                    .child(res_field(
                        p,
                        &s.res_width,
                        "res-width",
                        i18n::tr(lang, Key::SettingsWidth),
                        "1280",
                        |s: &mut LessState| &mut s.res_width,
                    ))
                    .child(res_field(
                        p,
                        &s.res_height,
                        "res-height",
                        i18n::tr(lang, Key::SettingsHeight),
                        "720",
                        |s: &mut LessState| &mut s.res_height,
                    )),
            ),
    );
    display_card
}
