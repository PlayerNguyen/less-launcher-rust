//! Minecraft-styled notched progress bar along the top of the launch bar.

use less_ui::{Palette, control};
use rune::{Color, El, Shape, el, row};

const NOTCH_STEP: f32 = 16.0;
const BAR_HEIGHT: f32 = control::LAUNCH_PROGRESS;
const INNER_HEIGHT: f32 = BAR_HEIGHT - 2.0;

/// Builds the notched progress bar along the top of the launch bar.
///
/// # Arguments
///
/// * `p` - Resolved theme palette used for the track, fill and notch colors.
/// * `percent` - Progress percentage; values over 100 are clamped to 100.
///
/// # Returns
///
/// A row element rendering the track and proportional fill shapes.
///
/// # Examples
///
/// ```rust,ignore
/// let bar = launch_progress(&palette, 45);
/// ```
pub(super) fn launch_progress(p: &Palette, percent: u8) -> El {
    let frac = f32::from(percent.min(100)) / 100.0;
    let (border, track, notch, fill, highlight, shadow, fill_notch) = if p.is_dark {
        (
            p.portal_top,
            p.portal_violet.alpha(0.34),
            p.portal_top.alpha(0.80),
            p.portal_violet,
            p.portal_amethyst,
            p.portal_top.alpha(0.32),
            p.portal_top,
        )
    } else {
        (
            p.accent_bright,
            p.bg_deep,
            p.accent_bright.alpha(0.35),
            p.portal_violet,
            p.portal_amethyst,
            p.accent_bright.alpha(0.30),
            p.bg_deep,
        )
    };

    let fill_el = el()
        .key("launch-progress-fill")
        .mt(1.0)
        .ml(1.0)
        .h(INNER_HEIGHT)
        .grow(frac.max(0.0001))
        .shape_with(move |[w, h], _| fill_shape(w, h, fill, highlight, shadow, fill_notch));
    let spacer = el().mt(1.0).h(INNER_HEIGHT).grow((1.0 - frac).max(0.0001));
    row()
        .key("launch-progress")
        .w_full()
        .h(BAR_HEIGHT)
        .a11y_hidden()
        .shape_with(move |[w, h], _| track_shape(w, h, border, track, notch))
        .child(fill_el)
        .child(spacer)
}

/// Builds the track shape with an outer border, inner track and periodic vertical notches.
///
/// # Arguments
///
/// * `w` - Width of the track in logical pixels.
/// * `h` - Height of the track in logical pixels.
/// * `border` - Color of the outermost border rectangle.
/// * `track` - Background color of the inner track.
/// * `notch` - Color of the vertical notch lines.
///
/// # Returns
///
/// The composed `Shape` for the progress track.
///
/// # Examples
///
/// ```rust,ignore
/// let shape = track_shape(200.0, 6.0, border, track, notch);
/// ```
fn track_shape(w: f32, h: f32, border: Color, track: Color, notch: Color) -> Shape {
    let mut shape = Shape::new().rect([0.0, 0.0, w, h], border);
    if w > 2.0 && h > 2.0 {
        shape = shape.rect([1.0, 1.0, w - 2.0, h - 2.0], track);
        let mut x = 1.0 + NOTCH_STEP;
        while x < w - 1.0 {
            shape = shape.rect([x, 1.0, 1.0, h - 2.0], notch);
            x += NOTCH_STEP;
        }
    }
    shape
}

/// Builds the fill shape with base fill, top highlight, bottom shadow and vertical notches.
///
/// # Arguments
///
/// * `w` - Width of the fill in logical pixels.
/// * `h` - Height of the fill in logical pixels.
/// * `fill` - Base fill color.
/// * `highlight` - Color of the top highlight band.
/// * `shadow` - Color of the bottom shadow band.
/// * `notch` - Color of the vertical notch lines.
///
/// # Returns
///
/// The composed `Shape` for the progress fill.
///
/// # Examples
///
/// ```rust,ignore
/// let shape = fill_shape(120.0, 4.0, fill, highlight, shadow, notch);
/// ```
fn fill_shape(
    w: f32,
    h: f32,
    fill: Color,
    highlight: Color,
    shadow: Color,
    notch: Color,
) -> Shape {
    let mut shape = Shape::new().rect([0.0, 0.0, w, h], fill);
    if w <= 0.0 || h <= 0.0 {
        return shape;
    }
    let top = (h * 0.22).max(1.0);
    let bottom = (h * 0.28).max(1.0);
    shape = shape
        .rect([0.0, 0.0, w, top], highlight)
        .rect([0.0, h - bottom, w, bottom], shadow);
    let mut x = NOTCH_STEP;
    while x < w {
        shape = shape.rect([x, 0.0, 1.0, h], notch);
        x += NOTCH_STEP;
    }
    shape
}
