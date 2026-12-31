use less_core::ThemeId;
use less_ui::Palette;
use rune::{AppSpec, Env};

use super::blur_overlay::BLUR_SIGMA;
use super::{BackdropColors, background_shader};
use crate::state::LessState;

#[test]
fn shader_spec_is_a_procedural_animated_fragment() {
    let spec = background_shader::backdrop_shader();
    let source = spec.source();
    assert_eq!(spec.entry_point(), "fs_main");
    assert!(!source.trim().is_empty());
    assert!(source.contains("@fragment"));
    assert!(source.contains("fn fs_main(in: RuneShaderIn)"));
    assert!(source.contains("u_rune.time"));
    assert!(source.contains("u_rune.params[9]"));
    assert!(source.contains("u_rune.params[10]"));
    assert!(source.contains("fn tree_mask("));
}

#[test]
fn every_theme_derives_readable_backdrop_colours() {
    for theme in ThemeId::ALL {
        let p = Palette::for_theme(theme);
        let c = BackdropColors::for_palette(&p);
        assert_ne!(c.sky_top, c.sky_horizon, "{theme:?} needs a sky gradient");
        assert_ne!(c.terrain_far, c.terrain_near, "{theme:?} needs terrain depth");
        assert!(c.cloud.a > 0.0, "{theme:?} clouds must be visible");
        assert!(c.rim.a > 0.0, "{theme:?} terrain rim must be visible");
        assert_eq!(c.sparkle.a > 0.0, p.is_dark, "{theme:?} star visibility");
        assert_eq!(c.night, if p.is_dark { 1.0 } else { 0.0 }, "{theme:?} day/night lighting");
    }
}

#[test]
fn onboarding_scenes_include_the_decorative_backdrop() {
    let spec = AppSpec {
        init: LessState::default,
        ..crate::app_spec()
    };
    let mut rt = rune::App::new(spec).headless_runtime((1360.0, 860.0), Env::new(true, 1.0));
    rt.frame(0.0);

    let keys: Vec<String> = rt
        .elements()
        .into_iter()
        .filter_map(|e| e.key)
        .collect();
    assert!(keys.iter().any(|k| k == "onboarding-backdrop"));
    assert!(keys.iter().any(|k| k == "onboarding-backdrop-blur"));
    assert!(keys.iter().any(|k| k == "onboarding-backdrop-scrim"));
    let blur = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("onboarding-backdrop-blur"))
        .expect("blur overlay exists");
    assert_eq!(blur.backdrop_blur, BLUR_SIGMA);
    assert!(blur.inert, "blur overlay stays non-interactive");
    assert!(keys.iter().any(|k| k == "onboarding-panel"));
    assert!(keys.iter().any(|k| k == "onboarding-submit"));
}
