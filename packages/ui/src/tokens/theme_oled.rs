//! True-black OLED dark palette.

use super::color;
use super::palette::c;
use crate::tokens::Palette;
use rune::Color;

impl Palette {
    /// Builds the true-black OLED dark theme palette.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`Palette`] with pure black backgrounds and high-contrast dark overlays.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let palette = Palette::oled();
    /// assert!(palette.is_dark);
    /// ```
    pub fn oled() -> Self {
        use color::*;
        let accent = accent();
        let accent_bright = accent_bright();
        Palette {
            is_dark: true,
            bg: c("#000000"),
            bg_deep: c("#000000"),
            panel: c("#050607"),
            card: c("#0a0b0d"),
            card_hover: c("#111316"),
            raised: c("#131619"),
            raised_2: c("#1a1e23"),
            field: c("#000000"),
            line: c("#1b1f25"),
            line_soft: c("#20252c"),
            line_strong: c("#2b323c"),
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
            danger_ink: Color::BLACK,
            cyan: cyan(),
            purple: purple(),
            portal_top: color::portal_top(),
            portal_bottom: color::portal_bottom(),
            portal_violet: color::portal_violet(),
            portal_amethyst: color::portal_amethyst(),
            portal_indigo: color::portal_indigo(),
            portal_fg: neutral_50(),
            scrim: Color::BLACK.alpha(0.70),
            shadow: Color::BLACK.alpha(0.60),
            loader_fabric: c("#d9b777"),
            loader_forge: c("#d9917f"),
        }
    }
}
