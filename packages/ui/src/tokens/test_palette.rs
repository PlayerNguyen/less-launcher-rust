use less_core::ThemeId;
use rune::Color;

use super::Palette;

fn contrast_ratio(a: Color, b: Color) -> f32 {
    let (hi, lo) = if a.luminance() > b.luminance() {
        (a.luminance(), b.luminance())
    } else {
        (b.luminance(), a.luminance())
    };
    (hi + 0.05) / (lo + 0.05)
}

#[test]
fn dark_and_oled_are_dark_themes() {
    assert!(Palette::dark().is_dark);
    assert!(Palette::oled().is_dark);
    assert!(!Palette::light().is_dark);
}

#[test]
fn oled_uses_true_black_surfaces() {
    let oled = Palette::oled();
    assert_eq!(oled.bg, Color::BLACK);
    assert_eq!(oled.bg_deep, Color::BLACK);
    assert_eq!(oled.field, Color::BLACK);
}

#[test]
fn for_theme_matches_each_constructor() {
    assert!(Palette::for_theme(ThemeId::Dark).is_dark);
    assert_eq!(Palette::for_theme(ThemeId::Oled).bg, Color::BLACK);
    assert!(!Palette::for_theme(ThemeId::Light).is_dark);
}

#[test]
fn danger_buttons_and_switch_knobs_stay_contrasting_on_every_theme() {
    for theme in ThemeId::ALL {
        let p = Palette::for_theme(theme);
        assert!(
            contrast_ratio(p.danger_ink, p.red) >= 4.5,
            "{theme:?} danger button contrast too low"
        );
        assert!(
            contrast_ratio(p.danger_ink, p.red_soft) >= 4.5,
            "{theme:?} danger hover contrast too low"
        );
        let kit = crate::themed_kit(&p);
        assert!(
            contrast_ratio(kit.c.knob_on, kit.c.bg_accent) >= 3.0,
            "{theme:?} switch knob contrast too low"
        );
    }
}

#[test]
fn primary_text_is_readable_on_every_theme() {
    for theme in ThemeId::ALL {
        let p = Palette::for_theme(theme);
        assert!(
            contrast_ratio(p.text_strong, p.bg) >= 7.0,
            "{theme:?} text_strong contrast too low"
        );
        assert!(
            contrast_ratio(p.text, p.card) >= 4.5,
            "{theme:?} body text contrast too low"
        );
        assert!(
            contrast_ratio(p.accent_ink, p.accent) >= 4.5,
            "{theme:?} accent button contrast too low"
        );
        assert!(
            contrast_ratio(p.accent_bright, p.card) >= 3.0,
            "{theme:?} accent text contrast too low"
        );
    }
}
