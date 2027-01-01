//! Default graphite dark palette.

use super::color;
use super::palette::c;
use crate::tokens::Palette;
use rune::Color;

impl Palette {
    /// Builds the default graphite dark theme palette.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`Palette`] with dark surfaces, restrained accent colors and dark scrim/shadow alphas.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let palette = Palette::dark();
    /// assert!(palette.is_dark);
    /// ```
    pub fn dark() -> Self {
        use color::*;
        let accent = accent();
        let accent_bright = accent_bright();
        Palette {
            is_dark: true,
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
            danger_ink: neutral_950(),
            cyan: cyan(),
            purple: purple(),
            portal_top: color::portal_top(),
            portal_bottom: color::portal_bottom(),
            portal_violet: color::portal_violet(),
            portal_amethyst: color::portal_amethyst(),
            portal_indigo: color::portal_indigo(),
            portal_fg: neutral_50(),
            scrim: Color::BLACK.alpha(0.55),
            shadow: Color::BLACK.alpha(0.45),
            loader_fabric: c("#d9b777"),
            loader_forge: c("#d9917f"),
        }
    }
}
