//! WGSL fragment shader for the onboarding Minecraft-style backdrop.

use rune::ShaderSpec;

/// Procedural layered-voxel backdrop; see `background.wgsl` for the fragment source.
pub(super) fn backdrop_shader() -> ShaderSpec {
    ShaderSpec::new(include_str!("background.wgsl"))
}
