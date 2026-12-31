//! Theme identifiers persisted with launcher settings.

use serde::{Deserialize, Serialize};

/// Visual theme applied to the launcher interface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeId {
    /// Default graphite dark theme.
    Dark,
    /// True-black OLED dark theme (default).
    #[default]
    Oled,
    /// Bright theme for daytime use.
    Light,
}

impl ThemeId {
    /// All selectable themes, in picker order.
    pub const ALL: [ThemeId; 3] = [ThemeId::Dark, ThemeId::Oled, ThemeId::Light];

    /// Stable code persisted in settings and used as select option values.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The lowercase code `dark`, `oled` or `light`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// assert_eq!(less_core::ThemeId::Oled.code(), "oled");
    /// ```
    pub const fn code(self) -> &'static str {
        match self {
            ThemeId::Dark => "dark",
            ThemeId::Oled => "oled",
            ThemeId::Light => "light",
        }
    }

    /// Parses a persisted theme code; unknown values return `None`.
    ///
    /// # Arguments
    ///
    /// * `code` - Persisted theme code such as `dark`, `oled` or `light`.
    ///
    /// # Returns
    ///
    /// The matching [`ThemeId`], or `None` when the code is unknown.
    ///
    /// # Examples
    ///
    /// ```rust
    /// assert_eq!(less_core::ThemeId::from_code("light"), Some(less_core::ThemeId::Light));
    /// ```
    pub const fn from_code(code: &str) -> Option<ThemeId> {
        match code.as_bytes() {
            b"dark" => Some(ThemeId::Dark),
            b"oled" => Some(ThemeId::Oled),
            b"light" => Some(ThemeId::Light),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "test_theme.rs"]
mod tests;
