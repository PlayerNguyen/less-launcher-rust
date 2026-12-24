//! Lightweight, dependency-free i18n for Less Launcher.

mod catalog_en;
mod catalog_vi;
mod key;
mod lang;
mod seed;
mod seed_en;
mod seed_vi;

pub use key::Key;
pub use lang::Lang;
pub use seed::{seed_instances, seed_modpacks, seed_news};

use less_core::{AccountKind, Loader, LogLevel, ModpackFilter, UsernameError};
use less_launch::LaunchPhase;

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
}
