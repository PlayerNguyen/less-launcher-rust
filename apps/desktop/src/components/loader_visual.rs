//! Shared icon and hue mapping for mod loaders and providers.

use less_core::Loader;
use less_ui::{Icon, Palette};
use rune::Color;

/// Icon and accent hue used to represent a mod loader.
///
/// # Arguments
///
/// * `loader` - Mod loader variant to look up.
/// * `p` - Resolved theme palette providing loader accent colors.
///
/// # Returns
///
/// A tuple of the loader's icon glyph and accent color.
///
/// # Examples
///
/// ```rust,ignore
/// let (glyph, color) = loader_visual(Loader::Fabric, &palette);
/// ```
pub(crate) fn loader_visual(loader: Loader, p: &Palette) -> (Icon, Color) {
    match loader {
        Loader::Vanilla => (Icon::Minecraft, p.loader_color(Loader::Vanilla)),
        Loader::Fabric => (Icon::Fabric, p.loader_color(Loader::Fabric)),
        Loader::Forge => (Icon::Forge, p.loader_color(Loader::Forge)),
        Loader::NeoForge => (Icon::NeoForge, p.loader_color(Loader::NeoForge)),
    }
}
