//! Well-known Mojang and mod-loader endpoints.

/// Mojang's launcher metadata: latest versions + list of every version manifest URL.
pub const VERSION_MANIFEST_URL: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

/// Base URL for Maven artifacts hosted by Mojang (libraries).
pub const LIBRARIES_BASE_URL: &str = "https://libraries.minecraft.net";

/// Base URL for hashed asset objects (`{base}/{first2}/{hash}`).
pub const RESOURCES_BASE_URL: &str = "https://resources.download.minecraft.net";
