//! Bright light palette for daytime use.

use super::palette::c;
use crate::tokens::Palette;
use rune::Color;

impl Palette {
    /// Builds the bright light theme palette for daytime use.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`Palette`] with light surfaces and darker accent/status colors for contrast.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let palette = Palette::light();
    /// assert!(!palette.is_dark);
    /// ```
    pub fn light() -> Self {
        let accent = c("#3d508a");
        let accent_bright = c("#2c4180");
        Palette {
            is_dark: false,
            bg: c("#f3f5f8"),
            bg_deep: c("#e8ecf1"),
            panel: c("#ffffff"),
            card: c("#ffffff"),
            card_hover: c("#f4f6f9"),
            raised: c("#eef1f5"),
            raised_2: c("#e3e8ef"),
            field: c("#ffffff"),
            line: c("#dde2ea"),
            line_soft: c("#e8ecf2"),
            line_strong: c("#c5cfdc"),
            text_strong: c("#0f141b"),
            text: c("#2b3441"),
            muted: c("#5d6979"),
            faint: c("#7c8899"),
            dim: c("#a6b1bf"),
            accent,
            accent_hover: c("#324478"),
            accent_bright,
            accent_ink: c("#f5f7fc"),
            accent_soft: accent.alpha(0.12),
            accent_line: accent_bright.alpha(0.28),
            amber: c("#9a6410"),
            red: c("#c43d47"),
            red_soft: c("#a92d38"),
            danger_ink: c("#f5f7fc"),
            cyan: c("#1b7285"),
            purple: c("#6a48ad"),
            portal_top: c("#eef1fa"),
            portal_bottom: c("#dde4f5"),
            portal_violet: c("#6a48ad"),
            portal_amethyst: c("#8f6ce0"),
            portal_indigo: c("#4a5ea8"),
            portal_fg: c("#2c4180"),
            scrim: Color::BLACK.alpha(0.42),
            shadow: Color::BLACK.alpha(0.14),
            loader_fabric: c("#8a6a2a"),
            loader_forge: c("#a8543f"),
        }
    }
}
