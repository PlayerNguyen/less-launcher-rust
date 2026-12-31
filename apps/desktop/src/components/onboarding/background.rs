//! Minecraft shader-pack style backdrop for the onboarding brand panel.
//!
//! GPU path: [`background_shader`] runs a procedural WGSL scene over the fallback subtree.
//! Fallback path: [`background_fallback`] paints layered voxel geometry with Rune primitives,
//! so headless snapshots and platforms without element shaders still show the scene.

mod background_fallback;
mod background_shader;
mod background_trees;
mod blur_overlay;

use less_ui::Palette;
use rune::{Color, El, ElementShader};

/// Palette-derived colours shared by the shader uniforms and the fallback geometry.
#[derive(Clone, Copy)]
pub(super) struct BackdropColors {
    pub sky_top: Color,
    pub sky_horizon: Color,
    pub glow: Color,
    pub terrain_far: Color,
    pub terrain_mid: Color,
    pub terrain_near: Color,
    pub cloud: Color,
    pub cloud_shade: Color,
    pub rim: Color,
    pub sparkle: Color,
    /// `1.0` for night (dark/OLED) palettes, `0.0` for the daytime light palette.
    pub night: f32,
}

impl BackdropColors {
    pub(super) fn for_palette(p: &Palette) -> Self {
        if p.is_dark {
            let sky_top = p.bg.mix(p.bg_deep, 0.55).mix(p.accent, 0.12);
            let sky_horizon = p.bg.mix(p.accent_bright, 0.30);
            let glow = p.amber.mix(p.accent_bright, 0.35);
            Self {
                sky_top,
                sky_horizon,
                glow,
                terrain_far: sky_horizon.mix(p.accent_bright, 0.20).mix(p.accent, 0.30),
                terrain_mid: sky_horizon.mix(p.accent, 0.55).mix(p.bg_deep, 0.30),
                terrain_near: p.bg_deep.mix(p.accent, 0.18),
                cloud: p.text_strong.alpha(0.16),
                cloud_shade: p.accent_bright.alpha(0.10),
                rim: p.accent_bright.mix(p.text_strong, 0.22),
                sparkle: p.text_strong.alpha(0.46),
                night: 1.0,
            }
        } else {
            let sky_top = p.bg.mix(p.accent_bright, 0.08);
            let sky_horizon = p.bg.mix(p.accent_bright, 0.22).mix(p.amber, 0.08);
            let glow = p.amber.mix(p.bg, 0.22);
            Self {
                sky_top,
                sky_horizon,
                glow,
                terrain_far: sky_horizon.mix(p.accent, 0.32),
                terrain_mid: sky_horizon.mix(p.accent, 0.55).mix(p.bg_deep, 0.22),
                terrain_near: p.bg_deep.mix(p.accent, 0.45),
                cloud: p.panel.alpha(0.62),
                cloud_shade: p.accent_bright.alpha(0.20),
                rim: p.accent_bright.mix(p.panel, 0.10),
                sparkle: Color::TRANSPARENT,
                night: 0.0,
            }
        }
    }

    fn shader(&self) -> ElementShader {
        let shader = ElementShader::new(background_shader::backdrop_shader()).with_clock();
        shader
            .uniform_color(self.sky_top)
            .uniform_color(self.sky_horizon)
            .uniform_color(self.glow)
            .uniform_color(self.terrain_far)
            .uniform_color(self.terrain_mid)
            .uniform_color(self.terrain_near)
            .uniform_color(self.cloud)
            .uniform_color(self.cloud_shade)
            .uniform_color(self.rim)
            .uniform_color(self.sparkle)
            .uniform_f32(self.night)
    }
}

pub(super) use blur_overlay::blur_overlay;

/// Builds the decorative backdrop element. It is `a11y_hidden`/`inert` and sits behind content.
pub(super) fn onboarding_background(p: &Palette) -> El {
    let colors = BackdropColors::for_palette(p);
    let shader = colors.shader();
    background_fallback::fallback(&colors).shader(shader)
}

#[cfg(test)]
#[path = "test_background.rs"]
mod tests;
