//! Resource project metadata and loader compatibility helpers.

use less_core::Loader;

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

/// Returns the Modrinth loader category id for a launcher loader, if any.
pub const fn loader_id(loader: Loader) -> Option<&'static str> {
    match loader {
        Loader::Vanilla => None,
        Loader::Fabric => Some("fabric"),
        Loader::Forge => Some("forge"),
        Loader::NeoForge => Some("neoforge"),
    }
}

/// Maps a Modrinth loader category id back to a launcher loader.
pub fn loader_from_id(id: &str) -> Option<Loader> {
    match id {
        "fabric" => Some(Loader::Fabric),
        "forge" => Some(Loader::Forge),
        "neoforge" => Some(Loader::NeoForge),
        _ => None,
    }
}

/// Human-readable loader pill label for a Modrinth loader category id.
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

/// One resource project from a provider search response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceProject {
    /// Stable provider project id.
    pub id: String,
    /// URL slug used for display keys.
    pub slug: String,
    /// Project title.
    pub title: String,
    /// Primary author or organization.
    pub author: String,
    /// Short description.
    pub description: String,
    /// Optional icon URL from the provider.
    pub icon_url: Option<String>,
    /// Optional cover/gallery image URL from the provider.
    pub cover_url: Option<String>,
    /// Total downloads.
    pub downloads: u64,
    /// Total followers.
    pub follows: u64,
    /// Provider category and loader ids.
    pub categories: Vec<String>,
    /// Supported Minecraft versions.
    pub versions: Vec<String>,
    /// Resource type the project was found under.
    pub resource_type: ResourceType,
    /// ISO publish timestamp.
    pub date_created: String,
    /// ISO last-update timestamp.
    pub date_modified: String,
    /// Latest provider version id, when available.
    pub latest_version: Option<String>,
    /// License label, when available.
    pub license: Option<String>,
}

impl ResourceProject {
    /// Known loader category ids supported by this project, in stable pill order.
    pub fn loaders(&self) -> Vec<&'static str> {
        KNOWN_LOADERS
            .iter()
            .copied()
            .filter(|loader| self.categories.iter().any(|category| category == loader))
            .collect()
    }

    /// Whether this mod project explicitly supports `loader`.
    pub fn supports_loader(&self, loader: Loader) -> bool {
        let Some(id) = loader_id(loader) else {
            return false;
        };
        self.categories.iter().any(|category| category == id)
    }

    /// Whether the project can be installed for an instance running `loader`.
    pub fn is_compatible(&self, loader: Loader) -> bool {
        if self.resource_type == ResourceType::Mod {
            self.supports_loader(loader)
        } else {
            true
        }
    }

    /// Whether the project lists `version` among its supported game versions.
    pub fn supports_version(&self, version: &str) -> bool {
        self.versions.is_empty()
            || self
                .versions
                .iter()
                .any(|supported| supported == version.trim())
    }

    /// Short date shown in card footers.
    pub fn updated_date(&self) -> &str {
        let raw = if self.date_modified.is_empty() {
            &self.date_created
        } else {
            &self.date_modified
        };
        raw.get(..10).unwrap_or(raw)
    }
}

/// Formats large counts (downloads/followers) compactly, e.g. `14.2M`.
pub fn format_count(count: u64) -> String {
    let compact = |value: f64, suffix: &str| {
        let text = format!("{value:.1}");
        let text = text.trim_end_matches(".0");
        format!("{text}{suffix}")
    };
    if count >= 1_000_000 {
        compact(count as f64 / 1_000_000.0, "M")
    } else if count >= 1_000 {
        compact(count as f64 / 1_000.0, "K")
    } else {
        count.to_string()
    }
}
