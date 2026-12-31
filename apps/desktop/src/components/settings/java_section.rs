//! Java section in General settings.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{ButtonKind, ButtonSize, Palette, action_button, spacing};
use rune::{El, Tx, col, row};

use super::layout::stacked_card;
use crate::state::LessState;

/// Builds the Java default path and JVM arguments cards for the General settings page.
///
/// # Arguments
///
/// * `s` - Current launcher state supplying the default Java path and JVM arguments.
/// * `p` - Resolved color palette for the active theme.
/// * `lang` - Active UI language used to localize labels and hints.
///
/// # Returns
///
/// A column layout element containing the Java path card with its detect button and the JVM
/// arguments card.
///
/// # Examples
///
/// ```rust,ignore
/// let p = Palette::for_theme(state.theme);
/// let section = java_section(&state, &p, state.lang);
/// ```
pub(super) fn java_section(s: &LessState, p: &Palette, lang: Lang) -> El {
    let path_field = less_ui::text_field(
        p,
        &s.default_java_path,
        "settings-java-path",
        i18n::tr(lang, Key::GeneralJavaPathTitle),
        i18n::tr(lang, Key::GeneralJavaPathPlaceholder),
        text_style::mono(12.5, 500.0),
        |s: &mut LessState| &mut s.default_java_path,
    )
    .min_w(0.0);
    let detect_button = action_button(
        p,
        "settings-java-path-detect",
        i18n::tr(lang, Key::SettingsAutoDetect),
        None,
        ButtonKind::Secondary,
        ButtonSize::Regular,
        |s: &mut LessState, tx: &mut Tx| s.detect_default_java(tx),
    );
    let path_card = stacked_card(
        p,
        "settings-java-default-path",
        i18n::tr(lang, Key::GeneralJavaPathTitle),
        i18n::tr(lang, Key::GeneralJavaPathHint),
        row()
            .w_full()
            .center_y()
            .gap(spacing::S2)
            .child(path_field)
            .child(detect_button),
    );
    let jvm_field = less_ui::text_field(
        p,
        &s.default_jvm_args,
        "settings-java-jvm-args",
        i18n::tr(lang, Key::GeneralJavaJvmArgsTitle),
        i18n::tr(lang, Key::GeneralJavaJvmArgsPlaceholder),
        text_style::mono(12.5, 500.0),
        |s: &mut LessState| &mut s.default_jvm_args,
    )
    .w_full();
    let jvm_card = stacked_card(
        p,
        "settings-java-default-jvm-args",
        i18n::tr(lang, Key::GeneralJavaJvmArgsTitle),
        i18n::tr(lang, Key::GeneralJavaJvmArgsHint),
        jvm_field,
    );
    col()
        .w_full()
        .gap(spacing::S2)
        .child(path_card)
        .child(jvm_card)
}
