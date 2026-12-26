//! Brand marks that are not part of the Lucide icon set.

use rune::Icon as Glyph;

/// Minecraft grass-block cube mark used to represent vanilla Minecraft.
///
/// SVG vectorization of the Minecraft grass block program icon from Wikimedia Commons
/// (`Updated Minecraft cube.svg`, CC0 / public-domain geometry; Minecraft is a trademark of
/// Mojang Studios). The artwork keeps its own colours, so it renders full-colour through
/// Rune's colour-icon path.
pub(super) static MINECRAFT: Glyph = Glyph::svg("minecraft", include_str!("../assets/minecraft_cube.svg"));
