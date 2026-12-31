//! Demo resource packs, data packs and shaders.

use less_discovery::{ResourceProject, ResourceType};

use super::support::{VERSIONS, project, typed};

/// Returns demo resource projects for a non-mod resource type.
/// # Arguments
/// * `resource_type` - Selected resource type.
/// # Returns
/// A vector of demo projects tagged with the requested type.
/// # Examples
/// ```rust,ignore
/// let _ = projects(resource_type);
/// ```
pub(super) fn projects(resource_type: ResourceType) -> Vec<ResourceProject> {
    let items = match resource_type {
        ResourceType::Resourcepack => resourcepacks(),
        ResourceType::Datapack => datapacks(),
        ResourceType::Shader => shaders(),
        ResourceType::Mod => Vec::new(),
    };
    items
        .into_iter()
        .map(|item| typed(item, resource_type))
        .collect()
}

/// Returns the demo resource pack projects.
/// # Arguments
/// No arguments.
/// # Returns
/// A vector of resource pack projects.
/// # Examples
/// ```rust,ignore
/// let _ = resourcepacks();
/// ```
fn resourcepacks() -> Vec<ResourceProject> {
    vec![
        project("fresh-animations", "Fresh Animations", "FreshLX", "Expressive animated mobs with vanilla-friendly models.", &["realistic", "16x"], VERSIONS, 48_200_000, 15_300, "2026-12-05"),
        project("faithful-32x", "Faithful 32x", "Faithful Resource Pack", "A double-resolution take on the classic look of Minecraft.", &["32x", "vanilla-like"], VERSIONS, 96_400_000, 11_200, "2026-11-30"),
        project("bare-bones", "Bare Bones", "Rabbie", "Clean, simple textures focused on readability.", &["16x", "minimal"], VERSIONS, 33_100_000, 6_700, "2026-11-12"),
        project("stay-true", "Stay True", "JoeCreates", "A subtle, cohesive refresh of the default art direction.", &["16x", "vanilla-like"], VERSIONS, 20_800_000, 4_200, "2026-10-22"),
        project("essential-gui", "Essential GUI", "Bommel", "A tidy interface refresh for survival and building.", &["gui", "16x"], &["1.20.1", "1.21.4"], 12_900_000, 2_900, "2026-10-03"),
        project("visual-effects", "Visual Effects+", "Kurumi", "Extra particles and ambience without changing the game feel.", &["ambient", "16x"], &["1.21.1", "1.21.4"], 8_600_000, 1_800, "2026-09-18"),
        project("spiffy-cubed", "Spiffy Cubed", "Spiffy", "Soft, painterly blocks with a clean modern palette.", &["32x", "painterly"], VERSIONS, 6_400_000, 1_300, "2026-09-08"),
        project("roundista", "Roundista", "Roundista Team", "Rounded resource pack with smooth shapes and UI.", &["32x", "gui"], VERSIONS, 5_800_000, 1_100, "2026-08-28"),
        project("mizunos", "Mizuno's 16 Craft", "Mizunomoto", "Warm, detailed fantasy textures with soft colors.", &["16x", "fantasy"], VERSIONS, 14_200_000, 2_700, "2026-10-19"),
        project("excalibur", "Excalibur", "Maffhew", "A cohesive medieval texture pack for builders.", &["32x", "medieval"], VERSIONS, 18_900_000, 3_500, "2026-11-06"),
        project("dramatic-skies", "Dramatic Skies", "Wanderer", "Rich clouds and atmospheric skyboxes.", &["sky", "16x"], &["1.20.1", "1.21.1"], 7_300_000, 1_500, "2026-09-02"),
        project("mcgui", "MCGUI", "MCGUI Team", "Sleek, readable menus and HUD elements.", &["gui", "dark"], VERSIONS, 9_700_000, 2_000, "2026-10-26"),
    ]
}

/// Returns the demo data pack projects.
/// # Arguments
/// No arguments.
/// # Returns
/// A vector of data pack projects.
/// # Examples
/// ```rust,ignore
/// let _ = datapacks();
/// ```
fn datapacks() -> Vec<ResourceProject> {
    vec![
        project("terralith-dp", "Terralith Data Pack", "Stardust Labs", "World generation overhaul for vanilla worlds.", &["worldgen"], VERSIONS, 18_200_000, 4_100, "2026-12-03"),
        project("incendium", "Incendium", "Stardust Labs", "Nether biomes, structures and challenges.", &["worldgen", "adventure"], VERSIONS, 9_300_000, 3_200, "2026-11-20"),
        project("veinminer-dp", "VeinMiner", "Miraculixx", "Mine whole ore veins with a single block break.", &["utility", "gameplay"], VERSIONS, 16_500_000, 2_700, "2026-11-02"),
        project("better-mob-grinding", "Better Mob Grinding", "AlturDrake", "Improved drops and experience from hostile mobs.", &["gameplay", "utility"], &["1.20.1", "1.21.1"], 4_300_000, 1_100, "2026-09-25"),
        project("aquamirae-dp", "Aquamirae Data Pack", "Fuzs", "Ocean ruins, shipwrecks and deep-sea encounters.", &["adventure"], &["1.20.1"], 2_800_000, 900, "2026-08-19"),
        project("timber-pack", "Timber", "Miraculixx", "Fell trees in one click with configurable drops.", &["utility"], VERSIONS, 6_100_000, 1_400, "2026-10-08"),
    ]
}

/// Returns the demo shader projects.
/// # Arguments
/// No arguments.
/// # Returns
/// A vector of shader projects.
/// # Examples
/// ```rust,ignore
/// let _ = shaders();
/// ```
fn shaders() -> Vec<ResourceProject> {
    vec![
        project("complementary", "Complementary Shaders", "EminGT", "Balanced shaders with performance and quality presets.", &["medium", "fantasy"], VERSIONS, 55_900_000, 19_800, "2026-12-07"),
        project("sildurs-vibrant", "Sildur's Vibrant Shaders", "Sildur", "Colorful lighting, water and weather effects.", &["high", "colorful"], VERSIONS, 37_400_000, 10_300, "2026-11-16"),
        project("bsl-shaders", "BSL Shaders", "CaptTatsu", "Customizable, atmospheric lighting for every setup.", &["medium", "realistic"], VERSIONS, 43_200_000, 12_100, "2026-11-25"),
        project("makeup-ultra-fast", "MakeUp - Ultra Fast", "X0nk", "Lightweight shader focused on low-end hardware.", &["low", "fast"], &["1.20.1", "1.21.1"], 14_800_000, 5_500, "2026-10-30"),
        project("photon", "Photon Shader", "SixthSurge", "Warm, cinematic lighting with soft clouds.", &["medium", "cinematic"], &["1.20.1", "1.21.4"], 11_400_000, 3_600, "2026-10-12"),
        project("rethinking-voxels", "Rethinking Voxels", "gri573", "Voxel-based colored lighting built on Complementary.", &["high", "realistic"], VERSIONS, 8_900_000, 2_400, "2026-09-29"),
    ]
}
