//! Lightweight, dependency-free i18n for Less Launcher.

mod catalog_en;
mod catalog_vi;
mod key;
mod lang;
mod seed;
mod seed_en;

pub use key::Key;
pub use lang::Lang;
pub use seed::{seed_instances, seed_modpacks, seed_news};

use less_core::{AccountKind, Loader, LogLevel, ModpackFilter, ThemeId, UsernameError};
use less_launch::{LaunchPhase, LaunchStage, ProgressSnapshot, format_bytes, format_eta, format_speed};

/// Look up a static message for `lang`.
pub fn tr(lang: Lang, key: Key) -> &'static str {
    match lang {
        Lang::Vi => catalog_vi::get(key),
        Lang::En => catalog_en::get(key),
    }
}

/// Look up a template and fill `{name}` placeholders.
pub fn tf(lang: Lang, key: Key, args: &[(&str, &str)]) -> String {
    let mut out = tr(lang, key).to_string();
    for (name, value) in args {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

pub fn loader_label(lang: Lang, loader: Loader) -> &'static str {
    let _ = lang;
    loader.label()
}

/// Localized theme name for settings pickers and summaries.
pub fn theme_label(lang: Lang, theme: ThemeId) -> &'static str {
    match theme {
        ThemeId::Dark => tr(lang, Key::ThemeDark),
        ThemeId::Oled => tr(lang, Key::ThemeOled),
        ThemeId::Light => tr(lang, Key::ThemeLight),
    }
}

/// Localized display name for a registered instance provider id.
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
pub fn wizard_argument_placeholder(lang: Lang, arg_id: &str) -> String {
    match arg_id {
        "name" => tr(lang, Key::PlaceholderInstanceName).to_string(),
        "fabric_loader_version" => tr(lang, Key::PlaceholderFabricLoader).to_string(),
        "forge_loader_version" => tr(lang, Key::PlaceholderForgeLoader).to_string(),
        "neoforge_loader_version" => tr(lang, Key::PlaceholderNeoForgeLoader).to_string(),
        _ => String::new(),
    }
}

pub fn modpack_filter_label(lang: Lang, filter: ModpackFilter) -> &'static str {
    match (lang, filter) {
        (_, ModpackFilter::Loader(l)) => l.label(),
        (Lang::Vi, ModpackFilter::All) => "Tất cả",
        (Lang::Vi, ModpackFilter::Performance) => "Tối ưu FPS",
        (Lang::En, ModpackFilter::All) => "All",
        (Lang::En, ModpackFilter::Performance) => "Performance boost",
    }
}

pub fn account_kind_label(lang: Lang, kind: AccountKind) -> &'static str {
    let _ = lang;
    kind.label()
}

pub fn log_level_label(lang: Lang, level: LogLevel) -> &'static str {
    let _ = lang;
    level.label()
}

pub fn username_error(lang: Lang, error: UsernameError) -> &'static str {
    match error {
        UsernameError::Empty => tr(lang, Key::ErrUsernameEmpty),
        UsernameError::Length => tr(lang, Key::ErrUsernameLength),
        UsernameError::Characters => tr(lang, Key::ErrUsernameCharacters),
    }
}

pub fn playtime_label(lang: Lang, hours: f32) -> String {
    match lang {
        Lang::Vi => format!("{hours:.1} giờ"),
        Lang::En => format!("{hours:.1} h"),
    }
}

pub fn launch_status_label(lang: Lang, phase: LaunchPhase) -> &'static str {
    match phase {
        LaunchPhase::Idle => tr(lang, Key::LaunchStatusIdle),
        LaunchPhase::Preparing => tr(lang, Key::LaunchStatusPreparing),
        LaunchPhase::Resources => tr(lang, Key::LaunchStatusResources),
        LaunchPhase::StartingJvm => tr(lang, Key::LaunchStatusStartingJvm),
        LaunchPhase::Running => tr(lang, Key::LaunchStatusRunning),
    }
}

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
