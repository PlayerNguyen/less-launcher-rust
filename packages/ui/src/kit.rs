//! Rune-kit theme bridge backed by the launcher's design tokens.

mod metrics;
mod palette;

use rune_kit::{FocusRingMetrics, Kit, Radius};

use crate::{Palette, control, radius};

/// Builds the rune-kit theme from the shared launcher palette and metrics.
///
/// # Arguments
///
/// * `p` - Active launcher palette whose surfaces, colors and dark-mode flag seed the kit.
///
/// # Returns
///
/// A rune-kit [`Kit`] with mapped palette, radii, typography, elevation and focus-ring metrics.
///
/// # Examples
///
/// ```rust,ignore
/// let kit = themed_kit(&palette);
/// ```
pub fn themed_kit(p: &Palette) -> Kit {
    let base = Kit::neutral(p.is_dark);
    let mut kit = Kit {
        dark: p.is_dark,
        c: palette::kit_palette(p),
        elevation: metrics::kit_elevation(p),
        radius: Radius {
            xs: radius::SM,
            sm: radius::DEFAULT,
            md: radius::MD,
            lg: radius::LG,
            xl: radius::XL,
        },
        ty: metrics::kit_type(),
        ..base
    };
    kit.metrics.focus_ring = Some(FocusRingMetrics {
        width: control::FOCUS_RING,
        offset: 1.0,
    });
    kit
}