//! Portal / Redstone Pulse visual tones for the launch button.

use less_launch::LaunchPhase;
use less_ui::{Icon, Palette};
use rune::Color;

pub(super) struct PlayTone {
    pub surface_top: Color,
    pub surface_bottom: Color,
    pub tint: Option<Color>,
    pub hover_tint: Color,
    pub border: Color,
    pub border_hover: Color,
    pub glow: Color,
    pub ring: Option<[(f32, Color); 5]>,
    pub pulse: bool,
    pub ring_rest_opacity: f32,
    pub fg: Color,
    pub icon: Icon,
    pub spinner: bool,
    pub pixels: bool,
    pub pixel_rest_opacity: f32,
    pub pixel_colors: [Color; 4],
}

impl PlayTone {
    /// Resolves the visual tone for the play button from the palette, instance availability and phase.
    ///
    /// # Arguments
    ///
    /// * `p` - Resolved theme palette providing portal, red and neutral colors.
    /// * `has_instance` - Whether an instance is selected; disables effects when false.
    /// * `phase` - Current launch phase selecting the running, busy or idle tone.
    ///
    /// # Returns
    ///
    /// A `PlayTone` describing all colors, icons, ring stops and animation flags.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let tone = PlayTone::for_state(&palette, true, LaunchPhase::Idle);
    /// ```
    pub(super) fn for_state(p: &Palette, has_instance: bool, phase: LaunchPhase) -> Self {
        if !has_instance {
            return Self {
                surface_top: p.raised,
                surface_bottom: p.panel,
                tint: None,
                hover_tint: p.accent_bright.alpha(0.03),
                border: p.line_soft,
                border_hover: p.line_soft,
                glow: p.bg_deep.alpha(0.55),
                ring: None,
                pulse: false,
                ring_rest_opacity: 1.0,
                fg: p.faint,
                icon: Icon::Play,
                spinner: false,
                pixels: false,
                pixel_rest_opacity: 1.0,
                pixel_colors: [Color::TRANSPARENT; 4],
            };
        }
        match phase {
            LaunchPhase::Running => Self {
                surface_top: p.portal_top,
                surface_bottom: p.portal_bottom,
                tint: Some(p.red.alpha(0.16)),
                hover_tint: p.red_soft.alpha(0.08),
                border: p.red.alpha(0.55),
                border_hover: p.red_soft.alpha(0.85),
                glow: p.red.alpha(0.38),
                ring: Some(red_ring(p)),
                pulse: true,
                ring_rest_opacity: 1.0,
                fg: p.portal_fg,
                icon: Icon::Stop,
                spinner: false,
                pixels: true,
                pixel_rest_opacity: 0.85,
                pixel_colors: [p.red_soft, p.red, p.red_soft.alpha(0.7), p.red.alpha(0.8)],
            },
            LaunchPhase::Preparing | LaunchPhase::Resources | LaunchPhase::StartingJvm => Self {
                surface_top: p.portal_top,
                surface_bottom: p.portal_bottom,
                tint: Some(p.bg_deep.alpha(0.35)),
                hover_tint: p.portal_amethyst.alpha(0.08),
                border: p.accent_line,
                border_hover: p.portal_amethyst.alpha(0.85),
                glow: p.portal_violet.alpha(0.30),
                ring: Some(portal_ring(p)),
                pulse: true,
                ring_rest_opacity: 0.82,
                fg: p.portal_amethyst,
                icon: Icon::Box,
                spinner: true,
                pixels: true,
                pixel_rest_opacity: 1.0,
                pixel_colors: [p.accent_bright, p.portal_amethyst, p.cyan, p.portal_violet],
            },
            LaunchPhase::Idle => Self {
                surface_top: p.portal_top,
                surface_bottom: p.portal_bottom,
                tint: None,
                hover_tint: p.portal_amethyst.alpha(0.08),
                border: p.accent_line,
                border_hover: p.portal_amethyst.alpha(0.85),
                glow: p.portal_violet.alpha(0.40),
                ring: Some(portal_ring(p)),
                pulse: true,
                ring_rest_opacity: 1.0,
                fg: p.portal_fg,
                icon: Icon::Play,
                spinner: false,
                pixels: true,
                pixel_rest_opacity: 0.0,
                pixel_colors: [p.portal_amethyst, p.portal_violet, p.portal_indigo, p.accent_bright],
            },
        }
    }
}

/// Builds the purple portal-gradient color stops for the pulsing play button ring.
///
/// # Arguments
///
/// * `p` - Resolved theme palette providing portal and accent colors.
///
/// # Returns
///
/// Five gradient stops as `(position, color)` pairs spanning positions 0.0 through 1.0.
///
/// # Examples
///
/// ```rust,ignore
/// let stops = portal_ring(&palette);
/// ```
fn portal_ring(p: &Palette) -> [(f32, Color); 5] {
    [
        (0.00, p.portal_indigo.alpha(0.28)),
        (0.15, p.portal_violet.alpha(0.96)),
        (0.24, p.portal_amethyst.alpha(0.92)),
        (0.36, p.portal_indigo.alpha(0.50)),
        (1.00, p.portal_indigo.alpha(0.28)),
    ]
}

/// Builds the red gradient color stops for the running (stop) play button ring.
///
/// # Arguments
///
/// * `p` - Resolved theme palette providing red colors.
///
/// # Returns
///
/// Five gradient stops as `(position, color)` pairs spanning positions 0.0 through 1.0.
///
/// # Examples
///
/// ```rust,ignore
/// let stops = red_ring(&palette);
/// ```
fn red_ring(p: &Palette) -> [(f32, Color); 5] {
    [
        (0.00, p.red.alpha(0.30)),
        (0.15, p.red.alpha(0.96)),
        (0.24, p.red_soft.alpha(0.92)),
        (0.36, p.red.alpha(0.50)),
        (1.00, p.red.alpha(0.30)),
    ]
}

#[cfg(test)]
#[path = "test_style.rs"]
mod tests;
