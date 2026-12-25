//! Tailwind-style design tokens for Less Launcher.
//!
//! Tokens are grouped by utility family (`spacing`, `radius`, `color`, `typography`,
//! `control`, `elevation`, `motion`) with Tailwind's familiar scale steps. Views should
//! compose [`crate::components`] and reference these tokens instead of hardcoding raw
//! spacing, radii, colors, or control metrics.

use less_core::{Loader, LogLevel};
use rune::Color;
use rune::tok::{TextStyle, type_};

/// Tailwind-compatible spacing scale (1 unit = 4 px; half steps are supported).
pub mod spacing {
    pub const PX: f32 = 1.0;
    pub const S0: f32 = 0.0;
    pub const S0_5: f32 = 2.0;
    pub const S1: f32 = 4.0;
    pub const S1_5: f32 = 6.0;
    pub const S2: f32 = 8.0;
    pub const S2_5: f32 = 10.0;
    pub const S3: f32 = 12.0;
    pub const S3_5: f32 = 14.0;
    pub const S4: f32 = 16.0;
    pub const S5: f32 = 20.0;
    pub const S6: f32 = 24.0;
    pub const S7: f32 = 28.0;
    pub const S8: f32 = 32.0;
    pub const S9: f32 = 36.0;
    pub const S10: f32 = 40.0;
    pub const S11: f32 = 44.0;
    pub const S12: f32 = 48.0;
    pub const S14: f32 = 56.0;
    pub const S16: f32 = 64.0;
    pub const S20: f32 = 80.0;
    pub const S24: f32 = 96.0;
    pub const S30: f32 = 120.0;
    pub const S40: f32 = 160.0;
    pub const S48: f32 = 192.0;
    pub const S60: f32 = 240.0;
    pub const S80: f32 = 320.0;
}

/// Tailwind-style corner radii (`rounded-sm` … `rounded-3xl`, plus `rounded-full`).
pub mod radius {
    pub const NONE: f32 = 0.0;
    pub const SM: f32 = 2.0;
    pub const DEFAULT: f32 = 4.0;
    pub const MD: f32 = 6.0;
    pub const LG: f32 = 8.0;
    pub const XL: f32 = 12.0;
    pub const R2XL: f32 = 16.0;
    pub const R3XL: f32 = 24.0;
    pub const FULL: f32 = 9999.0;
}

/// Tailwind-style control and layout metrics.
pub mod control {
    use super::spacing;

    pub const BORDER: f32 = 1.0;
    pub const FOCUS_RING: f32 = 1.0;
    pub const BUTTON_SM: f32 = 30.0;
    pub const BUTTON: f32 = 36.0;
    pub const FIELD: f32 = 38.0;
    pub const BUTTON_LG: f32 = 44.0;
    pub const FIELD_LG: f32 = 44.0;
    pub const ICON_TILE: f32 = 36.0;
    pub const ICON_TILE_SM: f32 = 28.0;
    pub const ICON_TILE_LG: f32 = 40.0;
    pub const AVATAR: f32 = 30.0;
    pub const AVATAR_LG: f32 = 46.0;
    pub const SIDEBAR: f32 = 226.0;
    pub const SIDEBAR_COMPACT: f32 = 64.0;
    pub const NAV_ITEM: f32 = 38.0;
    pub const TITLEBAR: f32 = 42.0;
    pub const LAUNCH_BAR: f32 = 76.0;
    pub const SIDEBAR_FOOTER: f32 = 79.0;
    pub const DIALOG_SM: f32 = 440.0;
    pub const DIALOG_LG: f32 = 540.0;
    pub const CONTENT_MAX: f32 = 800.0;
    pub const ACCOUNTS_MAX: f32 = 820.0;
    pub const SEARCH: f32 = 36.0;
    pub const SWITCH: f32 = 36.0;
    pub const SLIDER: f32 = 36.0;
    pub const BADGE_HEIGHT: f32 = 20.0;
    pub const GAP_XS: f32 = spacing::S1;
    pub const GAP_SM: f32 = spacing::S2;
    pub const GAP: f32 = spacing::S3;
    pub const GAP_LG: f32 = spacing::S4;
    pub const GAP_XL: f32 = spacing::S5;
    pub const PAD_CARD: f32 = spacing::S4;
    pub const PAD_CARD_LG: f32 = spacing::S5;
    pub const PAD_DIALOG: f32 = spacing::S6;
}

/// Tailwind color palette (neutral graphite scale used by the launcher theme).
pub mod color {
    use rune::Color;

    fn c(hex: &str) -> Color {
        rune::hex(hex).expect("valid palette hex")
    }

    pub fn neutral_950() -> Color {
        c("#0b0d10")
    }
    pub fn neutral_975() -> Color {
        c("#08090b")
    }
    pub fn neutral_900() -> Color {
        c("#0e1116")
    }
    pub fn neutral_850() -> Color {
        c("#13171d")
    }
    pub fn neutral_800() -> Color {
        c("#171c23")
    }
    pub fn neutral_750() -> Color {
        c("#1a2028")
    }
    pub fn neutral_700() -> Color {
        c("#212832")
    }
    pub fn neutral_950_field() -> Color {
        c("#0a0d11")
    }
    pub fn neutral_700_line() -> Color {
        c("#232a34")
    }
    pub fn neutral_800_line() -> Color {
        c("#1a2029")
    }
    pub fn neutral_600_line() -> Color {
        c("#303a47")
    }
    pub fn neutral_50() -> Color {
        c("#f2f4f7")
    }
    pub fn neutral_200() -> Color {
        c("#d5dbe3")
    }
    pub fn neutral_400() -> Color {
        c("#8f9aa9")
    }
    pub fn neutral_500() -> Color {
        c("#647081")
    }
    pub fn neutral_600() -> Color {
        c("#414b59")
    }
    pub fn accent() -> Color {
        c("#3d508a")
    }
    pub fn accent_hover() -> Color {
        c("#4a61a3")
    }
    pub fn accent_bright() -> Color {
        c("#a7b8ea")
    }
    pub fn accent_ink() -> Color {
        c("#f5f7fc")
    }
    pub fn amber() -> Color {
        c("#e3b566")
    }
    pub fn red() -> Color {
        c("#e2666d")
    }
    pub fn red_soft() -> Color {
        c("#f08a90")
    }
    pub fn cyan() -> Color {
        c("#6fb9c8")
    }
    pub fn purple() -> Color {
        c("#b79ae0")
    }
}

/// Semantic dark palette consumed by views and shared components.
#[derive(Clone, Copy, Debug)]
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

/// Tailwind-style typography scale used across the app.
pub mod text_style {
    use super::{TextStyle, type_};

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

    pub const fn mono(size: f32, weight: f32) -> TextStyle {
        TextStyle::new(size, weight).mono()
    }
}

/// Tailwind-style shadow/elevation values.
pub mod elevation {
    pub const SHADOW_SM_Y: f32 = 3.0;
    pub const SHADOW_SM_BLUR: f32 = 8.0;
    pub const SHADOW_MD_Y: f32 = 8.0;
    pub const SHADOW_MD_BLUR: f32 = 24.0;
    pub const SHADOW_LG_Y: f32 = 12.0;
    pub const SHADOW_LG_BLUR: f32 = 32.0;
    pub const SHADOW_XL_Y: f32 = 14.0;
    pub const SHADOW_XL_BLUR: f32 = 36.0;
    pub const SHADOW_2XL_Y: f32 = 18.0;
    pub const SHADOW_2XL_BLUR: f32 = 48.0;
    pub const SCRIM_ALPHA: f32 = 0.55;
    pub const TOAST_ALPHA: f32 = 0.45;
}

/// Motion tokens matching the rest of the desktop UI.
pub mod motion {
    pub const SNAPPY: rune::Spring = rune::tok::motion::SNAPPY;
}
