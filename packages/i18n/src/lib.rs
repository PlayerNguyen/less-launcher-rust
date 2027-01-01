//! Lightweight, dependency-free i18n for Less Launcher.

mod catalog_en;
mod catalog_vi;
mod key;
mod lang;
mod relative;
mod seed;
mod seed_en;

pub use key::Key;
pub use lang::Lang;
pub use relative::{last_played_label, relative_time_label, relative_timestamp_label};
pub use seed::{seed_instances, seed_modpacks, seed_news};

use less_core::{AccountKind, Loader, LogLevel, ModpackFilter, ThemeId, UsernameError};
use less_launch::{LaunchPhase, LaunchStage, ProgressSnapshot, format_bytes, format_eta, format_speed};

/// Look up a static message for `lang`.
///
/// # Arguments
///
/// * `lang` - Language to translate the message into.
/// * `key` - Message catalog key identifying the text to look up.
///
/// # Returns
///
/// The static, localized message string for `key` in `lang`.
///
/// # Examples
///
/// ```rust,ignore
/// let text = less_i18n::tr(Lang::En, Key::LaunchButtonIdle);
/// ```
pub fn tr(lang: Lang, key: Key) -> &'static str {
    match lang {
        Lang::Vi => catalog_vi::get(key),
        Lang::En => catalog_en::get(key),
    }
}

/// Look up a template and fill `{name}` placeholders.
///
/// # Arguments
///
/// * `lang` - Language to resolve the template in.
/// * `key` - Message catalog key whose text may contain `{name}` placeholders.
/// * `args` - Slice of `(placeholder_name, replacement_value)` pairs applied in order.
///
/// # Returns
///
/// A new `String` with every matching `{name}` placeholder replaced by its value.
///
/// # Examples
///
/// ```rust,ignore
/// let text = less_i18n::tf(Lang::En, Key::SelectInstanceLabel, &[("name", "ATM10")]);
/// ```
pub fn tf(lang: Lang, key: Key, args: &[(&str, &str)]) -> String {
    let mut out = tr(lang, key).to_string();
    for (name, value) in args {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// Returns the display label for a mod loader.
///
/// # Arguments
///
/// * `lang` - Language requested by the caller; currently unused because the loader labels are not localized.
/// * `loader` - Loader variant to produce a label for.
///
/// # Returns
///
/// The static display label for `loader`.
///
/// # Examples
///
/// ```rust,ignore
/// let label = less_i18n::loader_label(Lang::En, Loader::Fabric);
/// ```
pub fn loader_label(lang: Lang, loader: Loader) -> &'static str {
    let _ = lang;
    loader.label()
}

/// Localized theme name for settings pickers and summaries.
///
/// # Arguments
///
/// * `lang` - Language to translate the theme name into.
/// * `theme` - Theme variant to label.
///
/// # Returns
///
/// The static, localized display name for `theme`.
///
/// # Examples
///
/// ```rust,ignore
/// let label = less_i18n::theme_label(Lang::En, ThemeId::Dark);
/// ```
pub fn theme_label(lang: Lang, theme: ThemeId) -> &'static str {
    match theme {
        ThemeId::Dark => tr(lang, Key::ThemeDark),
        ThemeId::Oled => tr(lang, Key::ThemeOled),
        ThemeId::Light => tr(lang, Key::ThemeLight),
    }
}

/// Localized display name for a registered instance provider id.
///
/// # Arguments
///
/// * `lang` - Language to translate the provider name into.
/// * `provider_id` - Stable provider identifier such as `"vanilla"` or `"fabric"`.
///
/// # Returns
///
/// The localized provider display name, or `provider_id` unchanged when unknown.
///
/// # Examples
///
/// ```rust,ignore
/// let name = less_i18n::provider_label(Lang::En, "fabric");
/// ```
pub fn provider_label(lang: Lang, provider_id: &str) -> String {
    match provider_id {
        "vanilla" => tr(lang, Key::WizardVanillaName).to_string(),
        "fabric" => tr(lang, Key::WizardFabricName).to_string(),
        "forge" => tr(lang, Key::WizardForgeName).to_string(),
        "neoforge" => tr(lang, Key::WizardNeoForgeName).to_string(),
        _ => provider_id.to_string(),
    }
}

/// Localized label for a provider wizard argument id.
///
/// # Arguments
///
/// * `lang` - Language to translate the label into.
/// * `arg_id` - Wizard argument identifier such as `"name"` or `"minecraft_version"`.
///
/// # Returns
///
/// The localized field label, or `arg_id` unchanged when no translation exists.
///
/// # Examples
///
/// ```rust,ignore
/// let label = less_i18n::wizard_argument_label(Lang::En, "name");
/// ```
pub fn wizard_argument_label(lang: Lang, arg_id: &str) -> String {
    match arg_id {
        "name" => tr(lang, Key::FieldInstanceName).to_string(),
        "minecraft_version" => tr(lang, Key::FieldMcVersion).to_string(),
        "fabric_loader_version" => tr(lang, Key::FieldFabricLoader).to_string(),
        "forge_loader_version" => tr(lang, Key::FieldForgeLoader).to_string(),
        "neoforge_loader_version" => tr(lang, Key::FieldNeoForgeLoader).to_string(),
        _ => arg_id.to_string(),
    }
}

/// Localized placeholder for a text wizard argument id.
///
/// # Arguments
///
/// * `lang` - Language to translate the placeholder into.
/// * `arg_id` - Wizard argument identifier whose text field is being rendered.
///
/// # Returns
///
/// The localized placeholder text, or an empty string when the argument has none.
///
/// # Examples
///
/// ```rust,ignore
/// let placeholder = less_i18n::wizard_argument_placeholder(Lang::En, "name");
/// ```
pub fn wizard_argument_placeholder(lang: Lang, arg_id: &str) -> String {
    match arg_id {
        "name" => tr(lang, Key::PlaceholderInstanceName).to_string(),
        "fabric_loader_version" => tr(lang, Key::PlaceholderFabricLoader).to_string(),
        "forge_loader_version" => tr(lang, Key::PlaceholderForgeLoader).to_string(),
        "neoforge_loader_version" => tr(lang, Key::PlaceholderNeoForgeLoader).to_string(),
        _ => String::new(),
    }
}

/// Returns the display label for a modpack filter option.
///
/// # Arguments
///
/// * `lang` - Language to translate non-loader filter labels into.
/// * `filter` - Modpack filter variant to label.
///
/// # Returns
///
/// The static display label for `filter` in `lang`.
///
/// # Examples
///
/// ```rust,ignore
/// let label = less_i18n::modpack_filter_label(Lang::En, ModpackFilter::All);
/// ```
pub fn modpack_filter_label(lang: Lang, filter: ModpackFilter) -> &'static str {
    match (lang, filter) {
        (_, ModpackFilter::Loader(l)) => l.label(),
        (Lang::Vi, ModpackFilter::All) => "Tất cả",
        (Lang::Vi, ModpackFilter::Performance) => "Tối ưu FPS",
        (Lang::En, ModpackFilter::All) => "All",
        (Lang::En, ModpackFilter::Performance) => "Performance boost",
    }
}

/// Returns the display label for an account kind.
///
/// # Arguments
///
/// * `lang` - Language requested by the caller; currently unused because account labels are not localized.
/// * `kind` - Account kind variant to label.
///
/// # Returns
///
/// The static display label for `kind`.
///
/// # Examples
///
/// ```rust,ignore
/// let label = less_i18n::account_kind_label(Lang::En, AccountKind::Offline);
/// ```
pub fn account_kind_label(lang: Lang, kind: AccountKind) -> &'static str {
    let _ = lang;
    kind.label()
}

/// Returns the display label for a log level.
///
/// # Arguments
///
/// * `lang` - Language requested by the caller; currently unused because log level labels are not localized.
/// * `level` - Log level variant to label.
///
/// # Returns
///
/// The static display label for `level`.
///
/// # Examples
///
/// ```rust,ignore
/// let label = less_i18n::log_level_label(Lang::En, LogLevel::Info);
/// ```
pub fn log_level_label(lang: Lang, level: LogLevel) -> &'static str {
    let _ = lang;
    level.label()
}

/// Returns the localized error message for a username validation failure.
///
/// # Arguments
///
/// * `lang` - Language to translate the error message into.
/// * `error` - Username validation error variant to describe.
///
/// # Returns
///
/// The static, localized error message for `error`.
///
/// # Examples
///
/// ```rust,ignore
/// let message = less_i18n::username_error(Lang::En, UsernameError::Empty);
/// ```
pub fn username_error(lang: Lang, error: UsernameError) -> &'static str {
    match error {
        UsernameError::Empty => tr(lang, Key::ErrUsernameEmpty),
        UsernameError::Length => tr(lang, Key::ErrUsernameLength),
        UsernameError::Characters => tr(lang, Key::ErrUsernameCharacters),
    }
}

/// Formats an hour count as a localized playtime label.
///
/// # Arguments
///
/// * `lang` - Language controlling the unit suffix.
/// * `hours` - Playtime in hours, formatted with one decimal place.
///
/// # Returns
///
/// A localized string such as `"12.5 h"` or `"12.5 giờ"`.
///
/// # Examples
///
/// ```rust,ignore
/// let label = less_i18n::playtime_label(Lang::En, 12.5);
/// ```
pub fn playtime_label(lang: Lang, hours: f32) -> String {
    match lang {
        Lang::Vi => format!("{hours:.1} giờ"),
        Lang::En => format!("{hours:.1} h"),
    }
}

/// Returns the localized status label for a launch phase.
///
/// # Arguments
///
/// * `lang` - Language to translate the status label into.
/// * `phase` - Launch phase variant to label.
///
/// # Returns
///
/// The static, localized status label for `phase`.
///
/// # Examples
///
/// ```rust,ignore
/// let label = less_i18n::launch_status_label(Lang::En, LaunchPhase::Idle);
/// ```
pub fn launch_status_label(lang: Lang, phase: LaunchPhase) -> &'static str {
    match phase {
        LaunchPhase::Idle => tr(lang, Key::LaunchStatusIdle),
        LaunchPhase::Preparing => tr(lang, Key::LaunchStatusPreparing),
        LaunchPhase::Resources => tr(lang, Key::LaunchStatusResources),
        LaunchPhase::StartingJvm => tr(lang, Key::LaunchStatusStartingJvm),
        LaunchPhase::Running => tr(lang, Key::LaunchStatusRunning),
    }
}

/// Returns the localized label for a launch progress stage.
///
/// # Arguments
///
/// * `lang` - Language to translate the stage label into.
/// * `stage` - Launch stage variant to label.
///
/// # Returns
///
/// The static, localized stage label for `stage`.
///
/// # Examples
///
/// ```rust,ignore
/// let label = less_i18n::launch_stage_label(Lang::En, LaunchStage::Downloading);
/// ```
pub fn launch_stage_label(lang: Lang, stage: LaunchStage) -> &'static str {
    match stage {
        LaunchStage::Idle => tr(lang, Key::LaunchStageIdle),
        LaunchStage::Preparing => tr(lang, Key::LaunchStagePreparing),
        LaunchStage::Downloading => tr(lang, Key::LaunchStageDownloading),
        LaunchStage::Verifying => tr(lang, Key::LaunchStageVerifying),
        LaunchStage::Extracting => tr(lang, Key::LaunchStageExtracting),
        LaunchStage::Installing => tr(lang, Key::LaunchStageInstalling),
        LaunchStage::Starting => tr(lang, Key::LaunchStageStarting),
        LaunchStage::Running => tr(lang, Key::LaunchStageRunning),
    }
}

/// Formats byte totals/percentage plus speed/ETA for the active stage.
///
/// Non-network stages omit speed entirely instead of showing a misleading `0 B/s`.
///
/// # Arguments
///
/// * `lang` - Language used for the ETA suffix text.
/// * `snapshot` - Progress snapshot describing the current stage, byte counts, speed and ETA.
///
/// # Returns
///
/// A human-readable progress detail string joining the available parts with `" • "`.
///
/// # Examples
///
/// ```rust,ignore
/// let detail = less_i18n::launch_progress_detail(Lang::En, &snapshot);
/// ```
pub fn launch_progress_detail(lang: Lang, snapshot: &ProgressSnapshot) -> String {
    let mut parts = Vec::new();
    if snapshot.total_bytes > 0 {
        let percent = snapshot.percent().unwrap_or(0.0);
        parts.push(format!(
            "{} / {} ({percent:.0}%)",
            format_bytes(snapshot.completed_bytes),
            format_bytes(snapshot.total_bytes)
        ));
    } else if snapshot.completed_bytes > 0 {
        parts.push(format_bytes(snapshot.completed_bytes));
    }
    if snapshot.stage.is_network()
        && let Some(speed) = snapshot.speed_bytes_per_sec.filter(|speed| *speed > 0.0)
    {
        parts.push(format_speed(speed));
        if let Some(eta) = snapshot.eta_seconds.filter(|eta| *eta > 0.0) {
            parts.push(tf(
                lang,
                Key::LaunchProgressEta,
                &[("eta", &format_eta(eta))],
            ));
        }
    }
    parts.join(" • ")
}

/// Returns the localized label for the main launch button in a phase.
///
/// # Arguments
///
/// * `lang` - Language to translate the button label into.
/// * `phase` - Launch phase variant determining the button text.
///
/// # Returns
///
/// The static, localized launch button label for `phase`.
///
/// # Examples
///
/// ```rust,ignore
/// let label = less_i18n::launch_button_label(Lang::En, LaunchPhase::Idle);
/// ```
pub fn launch_button_label(lang: Lang, phase: LaunchPhase) -> &'static str {
    match phase {
        LaunchPhase::Idle => tr(lang, Key::LaunchButtonIdle),
        LaunchPhase::Preparing => tr(lang, Key::LaunchButtonPreparing),
        LaunchPhase::Resources => tr(lang, Key::LaunchButtonResources),
        LaunchPhase::StartingJvm => tr(lang, Key::LaunchButtonStartingJvm),
        LaunchPhase::Running => tr(lang, Key::LaunchButtonRunning),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_is_translated_in_both_languages() {
        for key in Key::ALL {
            assert!(!tr(Lang::Vi, *key).is_empty(), "vi missing {:?}", key);
            assert!(!tr(Lang::En, *key).is_empty(), "en missing {:?}", key);
        }
    }

    #[test]
    fn templates_replace_named_placeholders() {
        assert_eq!(
            tf(Lang::En, Key::SelectInstanceLabel, &[("name", "ATM10")]),
            "Select ATM10"
        );
        assert_eq!(
            tf(Lang::Vi, Key::SelectInstanceLabel, &[("name", "ATM10")]),
            "Chọn ATM10"
        );
    }

    #[test]
    fn language_cycles_and_has_labels() {
        assert_eq!(Lang::Vi.next(), Lang::En);
        assert_eq!(Lang::En.next(), Lang::Vi);
        assert!(!Lang::En.label().is_empty());
    }

    #[test]
    fn provider_and_wizard_copy_is_localized() {
        assert_ne!(
            provider_label(Lang::En, "vanilla"),
            provider_label(Lang::Vi, "vanilla")
        );
        assert_ne!(
            wizard_argument_label(Lang::En, "name"),
            wizard_argument_label(Lang::Vi, "name")
        );
        assert_ne!(
            wizard_argument_label(Lang::En, "minecraft_version"),
            wizard_argument_label(Lang::Vi, "minecraft_version")
        );
        assert_ne!(
            tr(Lang::En, Key::WizardGroupAvailable),
            tr(Lang::Vi, Key::WizardGroupAvailable)
        );
        assert_ne!(
            tr(Lang::En, Key::WizardGroupComingSoon),
            tr(Lang::Vi, Key::WizardGroupComingSoon)
        );
        assert_ne!(
            tr(Lang::En, Key::WizardManifestLoadingShort),
            tr(Lang::Vi, Key::WizardManifestLoadingShort)
        );
        assert_ne!(
            tr(Lang::En, Key::WizardManifestOfflineShort),
            tr(Lang::Vi, Key::WizardManifestOfflineShort)
        );
        assert!(
            tr(Lang::En, Key::WizardManifestOfflineHelp).contains("No internet connection")
        );
        assert!(
            tr(Lang::Vi, Key::WizardManifestOfflineHelp).contains("Không có kết nối mạng")
        );
        assert_eq!(tr(Lang::En, Key::WizardFabricName), "Fabric");
        assert_eq!(tr(Lang::Vi, Key::WizardOptiFineName), "OptiFine");
        assert_eq!(wizard_argument_label(Lang::En, "custom"), "custom");
        assert_eq!(wizard_argument_label(Lang::En, "fabric_loader_version"), "Fabric Loader");
        assert_eq!(provider_label(Lang::En, "fabric"), "Fabric");
    }

    #[test]
    fn launch_stage_and_progress_copy_are_localized_and_stage_aware() {
        assert_ne!(
            launch_stage_label(Lang::En, LaunchStage::Downloading),
            launch_stage_label(Lang::Vi, LaunchStage::Downloading)
        );
        let downloading = ProgressSnapshot {
            stage: LaunchStage::Downloading,
            completed_bytes: 152_300_000,
            total_bytes: 612_800_000,
            speed_bytes_per_sec: Some(12_400_000.0),
            eta_seconds: Some(37.0),
        };
        let text = launch_progress_detail(Lang::En, &downloading);
        assert!(text.contains(" MB / "), "{text}");
        assert!(text.contains("(25%)"), "{text}");
        assert!(text.contains("MB/s"), "{text}");
        assert!(text.contains("~37s remaining"), "{text}");

        let verifying = ProgressSnapshot {
            stage: LaunchStage::Verifying,
            speed_bytes_per_sec: None,
            eta_seconds: None,
            ..downloading.clone()
        };
        let text = launch_progress_detail(Lang::En, &verifying);
        assert!(!text.contains("MB/s"), "verifying must not show 0 B/s: {text}");
        assert!(!text.contains("remaining"), "{text}");
    }
}
