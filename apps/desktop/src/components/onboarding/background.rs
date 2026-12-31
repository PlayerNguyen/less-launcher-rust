//! Minecraft shader-pack style backdrop for the onboarding brand panel.
//!
//! GPU path: [`background_shader`] runs a procedural WGSL scene over the fallback subtree.
//! Fallback path: [`background_fallback`] paints layered voxel geometry with Rune primitives,
//! so headless snapshots and platforms without element shaders still show the scene.

mod background_fallback;
mod background_shader;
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
}

impl BackdropColors {
    pub(super) fn for_palette(p: &Palette) -> Self {
        if p.is_dark {
            let sky_top = p.bg.mix(p.bg_deep, 0.5).mix(p.accent, 0.08);
            let sky_horizon = p.bg.mix(p.accent_bright, 0.26);
            let glow = p.amber.mix(p.accent_bright, 0.45);
            Self {
                sky_top,
                sky_horizon,
                glow,
                terrain_far: sky_horizon.mix(p.accent_bright, 0.22).mix(p.accent, 0.24),
                terrain_mid: sky_horizon.mix(p.accent, 0.50).mix(p.bg_deep, 0.15),
                terrain_near: p.bg_deep.mix(p.accent, 0.22),
                cloud: p.text_strong.alpha(0.13),
                cloud_shade: p.accent_bright.alpha(0.08),
                rim: p.accent_bright.mix(p.text_strong, 0.15),
                sparkle: p.text_strong.alpha(0.34),
            }
        } else {
            let sky_top = p.bg.mix(p.accent_bright, 0.10);
            let sky_horizon = p.bg.mix(p.accent_bright, 0.24);
            let glow = p.amber.mix(p.bg, 0.30);
            Self {
                sky_top,
                sky_horizon,
                glow,
                terrain_far: sky_horizon.mix(p.accent, 0.34),
                terrain_mid: sky_horizon.mix(p.accent, 0.54).mix(p.bg_deep, 0.18),
                terrain_near: p.bg_deep.mix(p.accent, 0.48),
                cloud: p.panel.alpha(0.58),
                cloud_shade: p.accent_bright.alpha(0.18),
                rim: p.accent_bright.mix(p.panel, 0.15),
                sparkle: Color::TRANSPARENT,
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
