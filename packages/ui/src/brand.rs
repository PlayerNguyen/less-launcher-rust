//! Brand marks that are not part of the Lucide icon set.

use rune::Icon as Glyph;

/// Detailed Minecraft grass-block cube mark used to represent vanilla Minecraft.
///
/// Vectorised from the Minecraft 26.4 grass block item render (blockrender.dev, plains
/// biome tint `#91bd59`): 16x16 texel faces with per-face shading, 101 colours and 643
/// polygons. Minecraft is a trademark of Mojang Studios.
pub(super) static MINECRAFT: Glyph = Glyph::svg(
    "minecraft",
    include_str!("../assets/minecraft_cube.svg"),
);

/// Official Fabric logo, created by unascribed and released under CC0.
///
/// Vectorized on a 32x32 pixel grid from
/// `FabricMC/community/media/unascribed/png/fabric.png`.
pub(super) static FABRIC: Glyph = Glyph::svg(
    "fabric",
    include_str!("../assets/fabric.svg"),
);

/// Forge anvil mark from the official MinecraftForge logo (LGPL-2.1).
pub(super) static FORGE: Glyph = Glyph::svg(
    "forge",
    include_str!("../assets/forge.svg"),
);

/// Official NeoForge logo mark.
pub(super) static NEOFORGE: Glyph = Glyph::svg(
    "neoforge",
    include_str!("../assets/neoforge.svg"),
);
