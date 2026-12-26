//! Portal / Redstone Pulse visual tones for the launch button.

use less_launch::LaunchPhase;
use less_ui::{Icon, Palette};
use rune::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ToneKind {
    Unavailable,
    Idle,
    Busy,
    Running,
}

pub(super) struct PlayTone {
    pub kind: ToneKind,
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
    pub(super) fn for_state(p: &Palette, has_instance: bool, phase: LaunchPhase) -> Self {
        if !has_instance {
            return Self {
                kind: ToneKind::Unavailable,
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
                kind: ToneKind::Running,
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
                fg: p.text_strong,
                icon: Icon::Stop,
                spinner: false,
                pixels: true,
                pixel_rest_opacity: 0.85,
                pixel_colors: [p.red_soft, p.red, p.red_soft.alpha(0.7), p.red.alpha(0.8)],
            },
            LaunchPhase::Preparing | LaunchPhase::Resources | LaunchPhase::StartingJvm => Self {
                kind: ToneKind::Busy,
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
                fg: p.accent_bright,
                icon: Icon::Box,
                spinner: true,
                pixels: true,
                pixel_rest_opacity: 1.0,
                pixel_colors: [p.accent_bright, p.portal_amethyst, p.cyan, p.portal_violet],
            },
            LaunchPhase::Idle => Self {
                kind: ToneKind::Idle,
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
                fg: p.text_strong,
                icon: Icon::Play,
                spinner: false,
                pixels: true,
                pixel_rest_opacity: 0.0,
                pixel_colors: [p.portal_amethyst, p.portal_violet, p.portal_indigo, p.accent_bright],
            },
        }
    }
}

fn portal_ring(p: &Palette) -> [(f32, Color); 5] {
    [
        (0.00, p.portal_indigo.alpha(0.28)),
        (0.15, p.portal_violet.alpha(0.96)),
        (0.24, p.portal_amethyst.alpha(0.92)),
        (0.36, p.portal_indigo.alpha(0.50)),
        (1.00, p.portal_indigo.alpha(0.28)),
    ]
}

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
