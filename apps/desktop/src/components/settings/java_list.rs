//! Java profile list inside the settings card.

use less_i18n::{self as i18n, Key};
use less_ui::text_style;
use less_ui::{Icon, Palette, control, divider, icon, radius, spacing};
use rune::{Color, El, Tx, col, el, row, text};

use super::super::active_badge::active_badge;
use crate::state::LessState;

/// Builds the list of configured Java profiles with active and missing status indicators.
///
/// # Arguments
///
/// * `s` - Current launcher state providing the Java profiles and active index.
/// * `p` - Resolved theme palette used for styling.
/// * `lang` - Active UI language for localized labels.
///
/// # Returns
///
/// A column element listing each Java profile row or an empty-state message.
///
/// # Examples
///
/// ```rust,ignore
/// let list = java_list(&state, &palette, state.lang);
/// ```
pub(super) fn java_list(s: &LessState, p: &Palette, lang: less_i18n::Lang) -> El {
    let mut java_list = col().key("java-profile-list").w_full().gap(spacing::S0_5);
    if s.java_profiles.is_empty() {
        java_list = java_list.child(
            text(i18n::tr(lang, Key::SettingsJavaProfilesEmpty))
                .font(text_style::SM)
                .color(p.muted)
                .py(spacing::S2),
        );
    }
    for (idx, profile) in s.java_profiles.iter().enumerate() {
        let active = idx == s.active_java_profile;
        let installed = LessState::java_profile_installed(profile);
        let subtitle = match &profile.path {
            Some(path) if installed => path.clone(),
            Some(path) => format!(
                "{} · {}",
                i18n::tr(lang, Key::SettingsJavaProfileMissing),
                path
            ),
            None => i18n::tr(lang, Key::SettingsJavaProfileMissing).to_string(),
        };
        if idx > 0 {
            java_list = java_list.child(divider(p));
        }
        java_list = java_list.child(
            row()
                .key(format!("java-profile-{}", profile.id))
                .role("button")
                .label(profile.name.clone())
                .focusable(true)
                .w_full()
                .padding(spacing::S3)
                .center_y()
                .justify_between()
                .gap(spacing::S3)
                .fill(if active {
                    p.card_hover
                } else {
                    Color::TRANSPARENT
                })
                .hover(p.card_hover)
                .on_press(move |s: &mut LessState, _tx: &mut Tx| {
                    s.open_java_profile_dialog(idx);
                })
                .child(
                    row()
                        .center_y()
                        .gap(spacing::S3)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(
                            el().size(control::ICON_TILE, control::ICON_TILE)
                                .radius(radius::LG)
                                .center()
                                .fill(p.raised)
                                .border(control::BORDER, p.line_soft)
                                .shrink()
                                .child(icon(Icon::Cpu, 16.0, p.accent_bright)),
                        )
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(spacing::S0_5)
                                .child(
                                    row()
                                        .center_y()
                                        .gap(spacing::S2)
                                        .child(
                                            text(profile.name.clone())
                                                .font(text_style::BASE_SEMIBOLD)
                                                .color(p.text_strong)
                                                .truncate(),
                                        )
                                        .child(
                                            text(format!("Java {}", profile.major))
                                                .font(text_style::CAPTION)
                                                .color(p.faint),
                                        ),
                                )
                                .child(
                                    text(subtitle)
                                        .font(text_style::SM)
                                        .color(if installed { p.muted } else { p.amber })
                                        .truncate(),
                                ),
                        ),
                )
                .child(
                    row()
                        .center_y()
                        .gap(spacing::S2)
                        .children(active.then(|| {
                            active_badge(p, i18n::tr(lang, Key::SettingsJavaProfileActive))
                        }))
                        .child(icon(Icon::ChevronRight, 14.0, p.dim)),
                ),
        );
    }
    java_list
}
