//! Responsive sizing for the create-instance wizard dialog.

use less_ui::{control, spacing};

pub(crate) const WIDE_MIN: f32 = 1120.0;
pub(crate) const MEDIUM_MIN: f32 = 960.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DialogLayout {
    pub width: f32,
    pub max_height: f32,
    pub body_max_height: f32,
    pub compact: bool,
    pub rail_width: f32,
    pub outer_pad: f32,
    pub main_pad: f32,
    pub rail_pad: f32,
    pub main_inner_width: f32,
}

/// Header and footer chrome height kept outside the scrollable body.
const CHROME_HEIGHT: f32 = spacing::S5 + spacing::S4 + spacing::S4 * 2.0 + control::BUTTON + 24.0;

const WIDE_MARGIN_X: f32 = 48.0;
const COMPACT_MARGIN_X: f32 = 32.0;
const WIDE_MARGIN_Y: f32 = 48.0;
const COMPACT_MARGIN_Y: f32 = 32.0;
const COMPACT_MAX_WIDTH: f32 = 640.0;
const COMPACT_MIN_WIDTH: f32 = 320.0;

impl DialogLayout {
    /// Computes responsive dialog dimensions for the given window viewport.
    ///
    /// # Arguments
    ///
    /// * `window_width` - Available window width in logical pixels.
    /// * `window_height` - Available window height in logical pixels.
    ///
    /// # Returns
    ///
    /// A `DialogLayout` with constrained width, height limits, padding and rail sizing.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let layout = DialogLayout::for_viewport(1440.0, 900.0);
    /// assert!(!layout.compact);
    /// ```
    pub fn for_viewport(window_width: f32, window_height: f32) -> Self {
        let (compact, width, rail_width, outer_pad, main_pad, rail_pad) =
            if window_width >= WIDE_MIN {
                (
                    false,
                    (window_width - WIDE_MARGIN_X).min(control::DIALOG_XL),
                    control::DIALOG_RAIL,
                    spacing::S6,
                    spacing::S5,
                    spacing::S4,
                )
            } else if window_width >= MEDIUM_MIN {
                (
                    false,
                    (window_width - WIDE_MARGIN_X).min(control::DIALOG_XL),
                    control::DIALOG_RAIL - spacing::S3,
                    spacing::S5,
                    spacing::S4,
                    spacing::S3,
                )
            } else {
                (
                    true,
                    (window_width - COMPACT_MARGIN_X)
                        .clamp(COMPACT_MIN_WIDTH, COMPACT_MAX_WIDTH),
                    spacing::S0,
                    spacing::S4,
                    spacing::S4,
                    spacing::S3,
                )
            };
        let vertical_margin = if compact {
            COMPACT_MARGIN_Y
        } else {
            WIDE_MARGIN_Y
        };
        let max_height = (window_height - vertical_margin).max(spacing::S80);
        let body_max_height = (max_height - CHROME_HEIGHT).max(spacing::S40);
        let main_inner_width = if compact {
            width - main_pad * 2.0
        } else {
            width - rail_width - main_pad * 2.0
        };
        Self {
            width,
            max_height,
            body_max_height,
            compact,
            rail_width,
            outer_pad,
            main_pad,
            rail_pad,
            main_inner_width,
        }
    }
}
