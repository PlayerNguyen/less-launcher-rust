//! rune-kit elevation and typography metrics derived from launcher tokens.

use rune::Shadow;
use rune_kit::{Elevation, Type};

use crate::{Palette, text_style};

/// Builds a hairline ring shadow used as an outline around kit surfaces.
///
/// # Arguments
///
/// * `color` - Ring color.
///
/// # Returns
///
/// A [`Shadow`] with a `0.5` spread and no offset/blur.
///
/// # Examples
///
/// ```rust,ignore
/// let shadow = ring(palette.line);
/// ```
pub(super) fn ring(color: rune::Color) -> Shadow {
    Shadow {
        spread: 0.5,
        color,
        ..Shadow::default()
    }
}

/// Builds a soft drop shadow with a vertical offset and blur.
///
/// # Arguments
///
/// * `y` - Vertical offset in logical pixels.
/// * `blur` - Blur radius in logical pixels.
/// * `color` - Shadow color, usually a translucent black.
///
/// # Returns
///
/// A [`Shadow`] configured with the given offset, blur and color.
///
/// # Examples
///
/// ```rust,ignore
/// let shadow = drop(4.0, 8.0, palette.shadow);
/// ```
pub(super) fn drop(y: f32, blur: f32, color: rune::Color) -> Shadow {
    Shadow {
        y,
        blur,
        color,
        ..Shadow::default()
    }
}

/// Maps launcher elevation tokens into rune-kit elevation stacks.
///
/// # Arguments
///
/// * `p` - Active palette providing shadow and hairline colors.
///
/// # Returns
///
/// A rune-kit [`Elevation`] with raised, floating, overlay, button and input shadows.
///
/// # Examples
///
/// ```rust,ignore
/// let elevation = kit_elevation(&palette);
/// ```
pub(super) fn kit_elevation(p: &Palette) -> Elevation {
    let mut elevation = Elevation::default();

    elevation.raised = vec![drop(1.0, 2.0, p.shadow), ring(p.line_soft)];
    elevation.floating = vec![drop(4.0, 8.0, p.shadow), ring(p.line)];
    elevation.overlay = vec![drop(8.0, 16.0, p.shadow), ring(p.line)];
    elevation.button_neutral = vec![drop(1.0, 1.5, p.shadow), ring(p.line)];
    elevation.button_contrast = vec![drop(1.0, 1.5, p.shadow)];
    elevation.elements = vec![drop(0.5, 0.5, p.line_soft)];
    elevation.md = vec![drop(4.0, 8.0, p.shadow)];
    elevation.knob = vec![drop(1.0, 3.0, p.shadow)];
    elevation.with_input(vec![ring(p.line)])
}

/// Maps launcher typography tokens into rune-kit type roles.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// A rune-kit [`Type`] structure covering UI, body, caption and mono roles.
///
/// # Examples
///
/// ```rust,ignore
/// let typography = kit_type();
/// ```
pub(super) fn kit_type() -> Type {
    Type {
        ui: text_style::BASE_MED.lh(20.0),
        ui_medium: text_style::BASE_SEMIBOLD.lh(20.0),
        ui_compact: text_style::SM_MED.lh(16.0),
        small: text_style::CAPTION.lh(16.0),
        small_medium: text_style::SM_MED.lh(16.0),
        body: text_style::BASE.lh(21.0),
        body_medium: text_style::BASE_MED.lh(21.0),
        text_small: text_style::SM.lh(18.0),
        text_small_medium: text_style::SM_MED.lh(18.0),
        text_xsmall: text_style::CAPTION.lh(16.0),
        text_xsmall_medium: text_style::CAPTION.lh(16.0),
        mono: text_style::mono(12.0, 400.0).lh(18.0),
    }
}