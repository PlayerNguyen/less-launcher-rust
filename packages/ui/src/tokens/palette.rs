//! Semantic dark palette consumed by views and shared components.

use super::color;
use less_core::{Loader, LogLevel};
use rune::Color;

pub struct Palette {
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
}

impl Palette {
    pub fn dark() -> Self {
        use color::*;
        let accent = accent();
        let accent_bright = accent_bright();
        Palette {
            bg: neutral_950(),
            bg_deep: neutral_975(),
            panel: neutral_900(),
            card: neutral_850(),
            card_hover: neutral_800(),
            raised: neutral_750(),
            raised_2: neutral_700(),
            field: neutral_950_field(),
            line: neutral_700_line(),
            line_soft: neutral_800_line(),
            line_strong: neutral_600_line(),
            text_strong: neutral_50(),
            text: neutral_200(),
            muted: neutral_400(),
            faint: neutral_500(),
            dim: neutral_600(),
            accent,
            accent_hover: accent_hover(),
            accent_bright,
            accent_ink: accent_ink(),
            accent_soft: accent.alpha(0.28),
            accent_line: accent_bright.alpha(0.30),
            amber: amber(),
            red: red(),
            red_soft: red_soft(),
            cyan: cyan(),
            purple: purple(),
            portal_top: color::portal_top(),
            portal_bottom: color::portal_bottom(),
            portal_violet: color::portal_violet(),
            portal_amethyst: color::portal_amethyst(),
            portal_indigo: color::portal_indigo(),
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
            Loader::Fabric => rune::hex("#d9b777").expect("valid palette hex"),
            Loader::Forge => rune::hex("#d9917f").expect("valid palette hex"),
            Loader::NeoForge => self.purple,
        }
    }
}