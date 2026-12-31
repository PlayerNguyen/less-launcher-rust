//! Updates section in General settings.

use less_i18n::{self as i18n, Key, Lang};
use less_ui::text_style;
use less_ui::{
    ButtonKind, ButtonSize, Icon, Palette, action_button, card, divider, spacing, switch,
};
use rune::{El, Tx, col, row, text};

use super::layout::{group, setting_card};
use crate::state::{LessState, UpdateStatus};

/// Builds the Updates section with the status card and automatic check toggle.
///
/// # Arguments
///
/// * `s` - Current launcher state providing update status and update preferences.
/// * `p` - Resolved color palette for the active theme.
/// * `lang` - Active UI language used to localize labels and hints.
///
/// # Returns
///
/// A grouped layout element containing the update status card and auto-check card.
///
/// # Examples
///
/// ```rust,ignore
/// let section = updates_section(&state, &p, state.lang);
/// ```
pub(super) fn updates_section(s: &LessState, p: &Palette, lang: Lang) -> El {
    let auto_switch = switch(
        p,
        s.app_config.updates.auto_check,
        i18n::tr(lang, Key::UpdatesAutoCheck),
        |s: &mut LessState, tx: &mut Tx| s.toggle_auto_check_updates(tx),
    )
    .key("updates-auto-check-switch");
    let auto_card = setting_card(
        p,
        "settings-updates-auto-check",
        i18n::tr(lang, Key::UpdatesAutoCheck),
        i18n::tr(lang, Key::UpdatesAutoCheckHint),
        auto_switch,
    );
    let check_button = action_button(
        p,
        "updates-check-now",
        i18n::tr(lang, Key::UpdatesCheckNow),
        Some(Icon::RefreshCw),
        ButtonKind::Secondary,
        ButtonSize::Regular,
        |s: &mut LessState, tx: &mut Tx| s.check_for_updates(tx),
    );
    let heading = col()
        .w_full()
        .gap(spacing::S1)
        .child(
            text(i18n::tr(lang, Key::UpdatesTitle))
                .font(text_style::BASE_SEMIBOLD)
                .color(p.text_strong),
        )
        .child(
            text(i18n::tr(lang, Key::UpdatesSubtitle))
                .font(text_style::SM)
                .color(p.muted),
        );
    let status_row = row()
        .w_full()
        .center_y()
        .justify_between()
        .gap(spacing::S3)
        .child(
            text(status_label(s, lang))
                .key("updates-status-label")
                .font(text_style::SM)
                .color(p.muted),
        )
        .child(
            text(format!("v{}", less_version::version()))
                .font(text_style::mono(12.0, 500.0))
                .color(p.text_strong),
        );
    let env_row = row()
        .w_full()
        .justify_between()
        .gap(spacing::S3)
        .child(
            text(i18n::tr(lang, Key::AboutBuildEnvironment))
                .font(text_style::CAPTION)
                .color(p.faint),
        )
        .child(
            text(less_version::build_env())
                .font(text_style::mono(11.0, 500.0))
                .color(p.muted),
        );
    let actions = row().w_full().justify_end().child(check_button);
    let status_card = card(p).key("settings-updates-status").w_full().child(
        col()
            .w_full()
            .px(spacing::S4)
            .py(spacing::S4)
            .gap(spacing::S3)
            .child(heading)
            .child(divider(p))
            .child(status_row)
            .child(env_row)
            .child(actions),
    );
    group(
        p,
        i18n::tr(lang, Key::GeneralSectionUpdates),
        col()
            .w_full()
            .gap(spacing::S2)
            .child(status_card)
            .child(auto_card),
    )
}

/// Resolves the localized status text for the current updater state.
///
/// # Arguments
///
/// * `s` - Current launcher state containing the update status.
/// * `lang` - Active UI language used to localize the status text.
///
/// # Returns
///
/// A localized status string, including version or progress details when available.
///
/// # Examples
///
/// ```rust,ignore
/// let text = status_label(&state, state.lang);
/// ```
fn status_label(s: &LessState, lang: Lang) -> String {
    match &s.update_status {
        UpdateStatus::Idle => i18n::tr(lang, Key::UpdatesIdle).to_string(),
        UpdateStatus::Checking => i18n::tr(lang, Key::UpdatesChecking).to_string(),
        UpdateStatus::UpToDate => i18n::tr(lang, Key::UpdatesUpToDate).to_string(),
        UpdateStatus::Available(info) => {
            i18n::tf(lang, Key::UpdatesAvailable, &[("version", &info.version)])
        }
        UpdateStatus::Downloading { progress } => i18n::tf(
            lang,
            Key::UpdatesDownloading,
            &[("percent", &format!("{}", (progress * 100.0).round() as u32))],
        ),
        UpdateStatus::Verifying => i18n::tr(lang, Key::UpdatesVerifying).to_string(),
        UpdateStatus::Installing => i18n::tr(lang, Key::UpdatesInstalling).to_string(),
        UpdateStatus::Restarting => i18n::tr(lang, Key::UpdatesRestarting).to_string(),
        UpdateStatus::Failed(error) => i18n::tf(lang, Key::UpdatesFailed, &[("error", error)]),
    }
}
