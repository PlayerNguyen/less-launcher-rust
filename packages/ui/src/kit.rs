//! Rune-kit theme bridge backed by the launcher's design tokens.

use rune::Shadow;
use rune_kit::{Elevation, FocusRingMetrics, Kit, Palette as KitPalette, Radius, Type};

use crate::{Palette, control, radius, text_style};

fn ring(color: rune::Color) -> Shadow {
    Shadow {
        spread: 0.5,
        color,
        ..Shadow::default()
    }
}

fn drop(y: f32, blur: f32, color: rune::Color) -> Shadow {
    Shadow {
        y,
        blur,
        color,
        ..Shadow::default()
    }
}

/// Builds the rune-kit theme from the shared launcher palette and metrics.
pub fn themed_kit(p: &Palette) -> Kit {
    let base = Kit::neutral(true);
    let accent = p.accent;
    let state = |bg: rune::Color, fg: rune::Color, border: rune::Color| rune_kit::StateColors {
        bg,
        fg,
        border,
        icon: fg,
    };
    let c = KitPalette {
        page: p.bg,
        bg_base: p.card,
        bg_deep: p.bg_deep,
        layer_01: p.panel,
        layer_02: p.raised,
        layer_03: p.raised_2,
        layer_04: p.field,
        bg_inverse: p.text_strong,
        bg_contrast: p.text_strong,
        bg_button_neutral: p.raised,
        bg_icon_button_contrast: p.text_strong,
        bg_accent: accent,
        submit_highlight: rune::Color::WHITE.alpha(0.2),
        submit_hover: rune::Color::WHITE.alpha(0.12),
        submit_fg: p.accent_ink,
        submit_icon: p.accent_ink,
        text_base: p.text,
        text_muted: p.muted,
        text_faint: p.faint,
        text_inverse: p.accent_ink,
        text_contrast: p.accent_ink,
        text_accent: p.accent_bright,
        icon_base: p.text,
        icon_muted: p.muted,
        icon_faint: p.faint,
        icon_inverse: p.accent_ink,
        icon_contrast: p.accent_ink,
        icon_accent: p.accent_bright,
        border_muted: p.line_soft,
        border_base: p.line,
        border_strong: p.line_strong,
        border_focus: p.accent_bright,
        hover: p.card_hover,
        pressed: p.raised,
        contrast_hover: rune::Color::WHITE.alpha(0.10),
        contrast_pressed: rune::Color::WHITE.alpha(0.20),
        scrim: rune::Color::BLACK.alpha(0.55),
        depth_top: rune::Color::WHITE,
        depth_bottom: rune::Color::WHITE.alpha(0.0),
        white: rune::Color::WHITE,
        black: rune::Color::BLACK,
        knob: p.text_strong,
        knob_on: p.accent_bright,
        success: state(p.accent_soft, p.accent_bright, p.accent_line),
        warning: state(p.amber.alpha(0.14), p.amber, p.amber.alpha(0.30)),
        danger: state(p.red.alpha(0.14), p.red_soft, p.red.alpha(0.30)),
        info: state(p.cyan.alpha(0.14), p.cyan, p.cyan.alpha(0.30)),
        surface_base: p.card,
        surface_weak: p.panel,
        surface_hover: p.card_hover,
        surface_raised: p.raised,
        surface_raised_base: p.raised,
        surface_raised_hover: p.raised_2,
        surface_float: p.card,
        surface_disabled: p.panel,
        border_weak: p.line_soft,
        border_hover: p.line,
        border_active: p.accent_bright,
        border_disabled: p.line_soft,
        text_strong: p.text_strong,
        text_weak: p.muted,
        text_invert_strong: p.accent_ink,
        icon_weaker: p.faint,
        std_border: p.line,
        std_icon: p.muted,
        std_icon_invert: p.accent_ink,
        std_icon_strong: p.text_strong,
        std_text: p.text,
    };
    let mut elevation = Elevation::default();
    elevation.raised = vec![
        drop(1.0, 2.0, rune::Color::BLACK.alpha(0.35)),
        ring(p.line_soft),
    ];
    elevation.floating = vec![drop(4.0, 8.0, rune::Color::BLACK.alpha(0.45)), ring(p.line)];
    elevation.overlay = vec![
        drop(8.0, 16.0, rune::Color::BLACK.alpha(0.50)),
        ring(p.line),
    ];
    elevation.button_neutral = vec![drop(1.0, 1.5, rune::Color::BLACK.alpha(0.30)), ring(p.line)];
    elevation.button_contrast = vec![drop(1.0, 1.5, rune::Color::BLACK.alpha(0.30))];
    elevation.elements = vec![drop(0.5, 0.5, p.line_soft)];
    elevation.md = vec![drop(4.0, 8.0, rune::Color::BLACK.alpha(0.40))];
    elevation.knob = vec![drop(1.0, 3.0, rune::Color::BLACK.alpha(0.35))];
    let elevation = elevation.with_input(vec![ring(p.line)]);
    let ty = Type {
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
    };
    let mut kit = Kit {
        dark: true,
        c,
        elevation,
        radius: Radius {
            xs: radius::SM,
            sm: radius::DEFAULT,
            md: radius::MD,
            lg: radius::LG,
            xl: radius::XL,
        },
        ty,
        ..base
    };
    kit.metrics.focus_ring = Some(FocusRingMetrics {
        width: control::FOCUS_RING,
        offset: 1.0,
    });
    kit
}
