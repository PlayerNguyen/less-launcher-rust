//! Java profiles settings card wrapper.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Icon, Palette, action_button, card, spacing};
use rune::{El, Tx, col, row, text};

use crate::state::LessState;

/// Builds the Java profiles settings card wrapping the profile list and add action.
///
/// # Arguments
///
/// * `p` - Resolved theme palette used for styling.
/// * `lang` - Active UI language for localized labels.
/// * `java_list` - Prebuilt Java profile list element to embed in the card.
///
/// # Returns
///
/// A card element containing the header row and Java profile list.
///
/// # Examples
///
/// ```rust,ignore
/// let card = java_card(&palette, state.lang, java_list);
/// ```
pub(super) fn java_card(p: &Palette, lang: Lang, java_list: El) -> El {
    let java_card = card(p).key("settings-java").w_full().child(
        col()
            .w_full()
            .px(spacing::S4)
            .py(spacing::S4)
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
                            .grow(1.0)
                            .min_w(0.0)
                            .child(
                                text(i18n::tr(lang, Key::SettingsJavaProfilesTitle))
                                    .font(text_style::BASE_SEMIBOLD)
                                    .color(p.text_strong),
                            )
                            .child(
                                text(i18n::tr(lang, Key::SettingsJavaProfilesHint))
                                    .font(text_style::SM)
                                    .color(p.muted),
                            ),
                    )
                    .child(action_button(
                        p,
                        "java-profile-add",
                        i18n::tr(lang, Key::SettingsJavaProfileAdd),
                        Some(Icon::Plus),
                        ButtonKind::Secondary,
                        ButtonSize::Regular,
                        |s: &mut LessState, tx: &mut Tx| s.add_java_profile(tx),
                    )),
            )
            .child(java_list),
    );
    java_card
}
