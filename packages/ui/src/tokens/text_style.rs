//! Tailwind-style typography scale.

use rune::tok::{TextStyle, type_};

pub const XS: TextStyle = TextStyle::new(10.5, 500.0);
pub const SM: TextStyle = TextStyle::new(12.5, 400.0);
pub const SM_MED: TextStyle = TextStyle::new(12.5, 500.0);
pub const SM_SEMIBOLD: TextStyle = TextStyle::new(12.5, 600.0);
pub const CAPTION: TextStyle = TextStyle::new(11.5, 500.0);
pub const BASE: TextStyle = type_::BODY;
pub const BASE_MED: TextStyle = TextStyle::new(13.5, 500.0);
pub const BASE_SEMIBOLD: TextStyle = TextStyle::new(14.0, 600.0);
pub const LG: TextStyle = TextStyle::new(16.0, 600.0).tracking(-0.2);
pub const XL: TextStyle = TextStyle::new(22.0, 700.0).tracking(-0.4);
pub const XXL: TextStyle = TextStyle::new(34.0, 700.0).tracking(-0.8);
pub const XXXL: TextStyle = TextStyle::new(44.0, 700.0).tracking(-1.3).lh(50.0);
pub const BRAND: TextStyle = TextStyle::new(13.5, 600.0).tracking(-0.1);
pub const DIALOG_TITLE: TextStyle = TextStyle::new(18.0, 600.0).tracking(-0.3);
pub const NUMERIC: TextStyle = TextStyle::new(26.0, 700.0).tracking(-0.6);
pub const CARD_TITLE: TextStyle = TextStyle::new(15.0, 600.0);
pub const INPUT: TextStyle = TextStyle::new(13.0, 400.0);
pub const INPUT_MED: TextStyle = TextStyle::new(13.0, 500.0);
pub const BUTTON_BOLD: TextStyle = TextStyle::new(13.5, 700.0);
pub const BODY_LG: TextStyle = TextStyle::new(14.0, 400.0).lh(22.0);
pub const HEADLINE: TextStyle = TextStyle::new(26.0, 600.0).tracking(-0.6);
pub const INPUT_LG: TextStyle = TextStyle::new(14.0, 500.0);

// Legacy aliases kept for downstream consumers of `less-ui`.
pub const TINY: TextStyle = XS;
pub const SMALL: TextStyle = SM;
pub const SMALL_MED: TextStyle = SM_MED;
pub const SMALL_SEMIBOLD: TextStyle = SM_SEMIBOLD;
pub const BODY: TextStyle = BASE;
pub const BODY_MED: TextStyle = BASE_MED;
pub const BODY_SEMIBOLD: TextStyle = BASE_SEMIBOLD;
pub const TITLE: TextStyle = LG;
pub const HEADING: TextStyle = XL;
pub const HERO: TextStyle = XXL;
pub const DISPLAY: TextStyle = XXXL;

/// Creates a monospace text style at the requested size and weight.
///
/// # Arguments
///
/// * `size` - Font size in logical pixels.
/// * `weight` - Font weight value, for example `400.0` or `600.0`.
///
/// # Returns
///
/// A monospace [`TextStyle`] with the given size and weight.
///
/// # Examples
///
/// ```rust,ignore
/// let style = less_ui::text_style::mono(12.0, 500.0);
/// ```
pub const fn mono(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).mono()
}
