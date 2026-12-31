//! Loader metadata and compatibility helpers for resource projects.

use less_core::Loader;

use super::ResourceProject;
use crate::ResourceType;

/// Modrinth loader category ids shown as pills on resource cards.
pub const KNOWN_LOADERS: &[&str] = &[
    "fabric",
    "forge",
    "neoforge",
    "quilt",
    "liteloader",
    "rift",
    "modloader",
];

/// Returns the Modrinth loader category id for a launcher loader.
/// # Arguments
/// * `loader` - Mod loader filter, when applicable.
/// # Returns
/// `Some` loader id such as `fabric`, or `None` for vanilla.
/// # Examples
/// ```rust,ignore
/// let _ = loader_id(loader);
/// ```
pub const fn loader_id(loader: Loader) -> Option<&'static str> {
    match loader {
        Loader::Vanilla => None,
        Loader::Fabric => Some("fabric"),
        Loader::Forge => Some("forge"),
        Loader::NeoForge => Some("neoforge"),
    }
}

/// Maps a Modrinth loader category id back to a launcher loader.
/// # Arguments
/// * `id` - Resource identifier.
/// # Returns
/// The matching launcher loader, if the id is supported.
/// # Examples
/// ```rust,ignore
/// let _ = loader_from_id(id);
/// ```
pub fn loader_from_id(id: &str) -> Option<Loader> {
    match id {
        "fabric" => Some(Loader::Fabric),
        "forge" => Some(Loader::Forge),
        "neoforge" => Some(Loader::NeoForge),
        _ => None,
    }
}

/// Returns the display label for a Modrinth loader category id.
/// # Arguments
/// * `id` - Resource identifier.
/// # Returns
/// A static human-readable loader label or `Other`.
/// # Examples
/// ```rust,ignore
/// let _ = loader_label(id);
/// ```
pub fn loader_label(id: &str) -> &'static str {
    match id {
        "fabric" => "Fabric",
        "forge" => "Forge",
        "neoforge" => "NeoForge",
        "quilt" => "Quilt",
        "liteloader" => "LiteLoader",
        "rift" => "Rift",
        "modloader" => "ModLoader",
        _ => "Other",
    }
}

impl ResourceProject {
/// Returns known loader category ids supported by a resource project.
/// # Arguments
/// No arguments.
/// # Returns
/// Loader ids in stable pill display order.
/// # Examples
/// ```rust,ignore
/// let _ = value.loaders();
/// ```
    pub fn loaders(&self) -> Vec<&'static str> {
        KNOWN_LOADERS
            .iter()
            .copied()
            .filter(|loader| self.categories.iter().any(|category| category == loader))
            .collect()
    }

/// Checks whether a project explicitly supports a launcher loader.
/// # Arguments
/// * `loader` - Mod loader filter, when applicable.
/// # Returns
/// `true` when the loader id appears in project categories.
/// # Examples
/// ```rust,ignore
/// let _ = value.supports_loader(/* value */);
/// ```
    pub fn supports_loader(&self, loader: Loader) -> bool {
        let Some(id) = loader_id(loader) else {
            return false;
        };
        self.categories.iter().any(|category| category == id)
    }

/// Checks whether a project can be installed for an instance loader.
/// # Arguments
/// * `loader` - Mod loader filter, when applicable.
/// # Returns
/// `true` when the loader is supported or the resource is loader-independent.
/// # Examples
/// ```rust,ignore
/// let _ = value.is_compatible(/* value */);
/// ```
    pub fn is_compatible(&self, loader: Loader) -> bool {
        if self.resource_type == ResourceType::Mod {
            self.supports_loader(loader)
        } else {
            true
        }
    }
}
