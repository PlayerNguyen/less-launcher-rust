//! Semantic palette consumed by views and shared components.

use less_core::{Loader, LogLevel, ThemeId};
use rune::Color;

pub(super) fn c(hex: &str) -> Color {
    rune::hex(hex).expect("valid palette hex")
}

pub struct Palette {
    pub is_dark: bool,
    pub bg: Color,
    pub bg_deep: Color,
    pub panel: Color,
    pub card: Color,
    pub card_hover: Color,
    pub raised: Color,
    pub raised_2: Color,
    pub field: Color,
    pub line: Color,
    pub line_soft: Color,
    pub line_strong: Color,
    pub text_strong: Color,
    pub text: Color,
    pub muted: Color,
    pub faint: Color,
    pub dim: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_bright: Color,
    pub accent_ink: Color,
    pub accent_soft: Color,
    pub accent_line: Color,
    pub amber: Color,
    pub red: Color,
    pub red_soft: Color,
    pub cyan: Color,
    pub purple: Color,
    pub portal_top: Color,
    pub portal_bottom: Color,
    pub portal_violet: Color,
    pub portal_amethyst: Color,
    pub portal_indigo: Color,
    pub portal_fg: Color,
    pub scrim: Color,
    pub shadow: Color,
    pub loader_fabric: Color,
    pub loader_forge: Color,
}

impl Palette {
    /// Resolves the palette for a persisted [`ThemeId`].
    pub fn for_theme(theme: ThemeId) -> Self {
        match theme {
            ThemeId::Dark => Self::dark(),
            ThemeId::Oled => Self::oled(),
            ThemeId::Light => Self::light(),
        }
    }

    pub fn log_color(&self, level: LogLevel) -> Color {
        match level {
            LogLevel::Info => self.accent_bright,
            LogLevel::Warn => self.amber,
            LogLevel::Error => self.red_soft,
        }
    }

    /// Muted hue associated with a mod loader, used for tiles and card art strips.
    pub fn loader_color(&self, loader: Loader) -> Color {
        match loader {
            Loader::Vanilla => self.accent_bright,
            Loader::Fabric => self.loader_fabric,
            Loader::Forge => self.loader_forge,
            Loader::NeoForge => self.purple,
        }
    }
}

#[cfg(test)]
#[path = "test_palette.rs"]
mod tests;
