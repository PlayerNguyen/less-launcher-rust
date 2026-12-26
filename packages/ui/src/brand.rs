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
