//! rune-kit elevation and typography metrics derived from launcher tokens.

use rune::Shadow;
use rune_kit::{Elevation, Type};

use crate::{Palette, text_style};

pub(super) fn ring(color: rune::Color) -> Shadow {
    Shadow {
        spread: 0.5,
        color,
        ..Shadow::default()
    }
}

pub(super) fn drop(y: f32, blur: f32, color: rune::Color) -> Shadow {
    Shadow {
        y,
        blur,
        color,
        ..Shadow::default()
    }
}

pub(super) fn kit_elevation(p: &Palette) -> Elevation {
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
    elevation.with_input(vec![ring(p.line)])
}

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