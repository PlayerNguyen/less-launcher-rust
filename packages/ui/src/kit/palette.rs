//! rune-kit palette mapping from launcher tokens.

use rune_kit::Palette as KitPalette;

use crate::Palette;

/// Maps launcher semantic tokens into a rune-kit palette.
///
/// # Arguments
///
/// * `p` - Active launcher palette supplying surface, text, border and status colors.
///
/// # Returns
///
/// A rune-kit palette with every kit surface/state color derived from `p`.
///
/// # Examples
///
/// ```rust,ignore
/// let kit_palette = kit_palette(&palette);
/// ```
pub(super) fn kit_palette(p: &Palette) -> KitPalette {
    let accent = p.accent;
    let knob = if p.is_dark { p.text_strong } else { p.panel };
    let switch_off_track = if p.is_dark { p.field } else { p.raised_2 };
    let state = |bg: rune::Color, fg: rune::Color, border: rune::Color| rune_kit::StateColors {
        bg,
        fg,
        border,
        icon: fg,
    };
    KitPalette {
        page: p.bg,
        bg_base: p.card,
        bg_deep: p.bg_deep,
        layer_01: p.panel,
        layer_02: p.raised,
        layer_03: p.raised_2,
        layer_04: switch_off_track,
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
        scrim: p.scrim,
        depth_top: rune::Color::WHITE,
        depth_bottom: rune::Color::WHITE.alpha(0.0),
        white: rune::Color::WHITE,
        black: rune::Color::BLACK,
        knob,
        knob_on: p.accent_ink,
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
    }
}