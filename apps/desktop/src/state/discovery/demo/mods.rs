//! Demo mod projects covering loader compatibility states.

use less_discovery::ResourceProject;

use super::support::{VERSIONS, project};

/// Returns the demo mod projects covering loader compatibility.
/// # Arguments
/// No arguments.
/// # Returns
/// A vector of demo mod projects.
/// # Examples
/// ```rust,ignore
/// let _ = projects();
/// ```
pub(super) fn projects() -> Vec<ResourceProject> {
    vec![
        project("sodium", "Sodium", "CaffeineMC", "A high-performance rendering engine replacement for Minecraft.", &["fabric", "neoforge", "quilt", "optimization"], VERSIONS, 272_412_627, 44_240, "2026-12-08"),
        project("create", "Create", "simibubi", "Engineer mechanical contraptions, factories and trains.", &["fabric", "forge", "neoforge", "quilt"], VERSIONS, 98_400_000, 31_500, "2026-12-04"),
        project("lithium", "Lithium", "CaffeineMC", "No-compromises game logic and server optimization mod.", &["fabric", "quilt", "optimization"], VERSIONS, 142_000_000, 18_200, "2026-11-29"),
        project("jei", "Just Enough Items", "mezz", "Recipe and item viewing for every modded setup.", &["fabric", "forge", "neoforge"], VERSIONS, 210_500_000, 22_800, "2026-12-02"),
        project("fabric-api", "Fabric API", "FabricMC", "Core hooks and interoperability for Fabric mods.", &["fabric"], VERSIONS, 301_000_000, 25_900, "2026-12-10"),
        project("iris", "Iris Shaders", "CaffeineMC", "Shader support with Sodium for modern Minecraft versions.", &["fabric", "neoforge", "quilt"], VERSIONS, 88_300_000, 16_400, "2026-12-06"),
        project("mod-menu", "Mod Menu", "Prospector", "In-game mod configuration and catalogue browser.", &["fabric"], VERSIONS, 120_000_000, 12_700, "2026-11-21"),
        project("cloth-config", "Cloth Config API", "shedaniel", "Configuration library for Fabric, Forge and NeoForge.", &["fabric", "forge", "neoforge"], VERSIONS, 155_900_000, 9_800, "2026-11-18"),
        project("ferrite-core", "FerriteCore", "malte0811", "Memory usage optimizations for Minecraft.", &["fabric", "forge", "neoforge"], VERSIONS, 61_200_000, 7_300, "2026-10-27"),
        project("appleskin", "AppleSkin", "squeek502", "Food value and saturation information overlays.", &["fabric", "forge", "neoforge"], VERSIONS, 74_800_000, 8_100, "2026-10-14"),
        project("architectury", "Architectury API", "architectury", "Shared abstraction layer for cross-loader mods.", &["fabric", "forge", "neoforge"], VERSIONS, 93_500_000, 6_900, "2026-12-01"),
        project("terralith", "Terralith", "Stardust Labs", "Overhaul the overworld with nearly 100 new biomes.", &["fabric", "forge", "neoforge"], &["1.20.1", "1.21.1"], 31_450_000, 9_400, "2026-12-03"),
        project("waystones", "Waystones", "BlayTheNinth", "Craft teleport waystones to travel between distant places.", &["fabric", "forge", "neoforge"], VERSIONS, 52_300_000, 7_900, "2026-11-09"),
        project("jade", "Jade", "Snownee", "See what block or entity you are looking at.", &["fabric", "forge", "neoforge"], VERSIONS, 81_200_000, 10_600, "2026-10-31"),
        project("mekanism", "Mekanism", "bradyaidanc", "High-tech machinery, energy and ore processing.", &["forge", "neoforge"], &["1.20.1", "1.21.1"], 47_600_000, 13_400, "2026-11-27"),
        project("farmers-delight", "Farmer's Delight", "vectorwing", "Farming, cooking and delicious new meals.", &["fabric", "forge", "neoforge"], VERSIONS, 68_900_000, 11_800, "2026-12-02"),
    ]
}
