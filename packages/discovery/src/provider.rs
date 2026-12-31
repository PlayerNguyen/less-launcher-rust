//! Supported external resource providers.

/// A source of Minecraft resources.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ResourceProvider {
    /// Modrinth's public v2 API (available).
    #[default]
    Modrinth,
    /// CurseForge integration (planned, not wired up yet).
    CurseForge,
}

impl ResourceProvider {
    /// All selectable providers in picker order.
    pub const ALL: [ResourceProvider; 2] = [ResourceProvider::Modrinth, ResourceProvider::CurseForge];

    /// Stable provider code used in select option values and tests.
    pub const fn code(self) -> &'static str {
        match self {
            ResourceProvider::Modrinth => "modrinth",
            ResourceProvider::CurseForge => "curseforge",
        }
    }

    /// Human-readable provider label.
    pub const fn label(self) -> &'static str {
        match self {
            ResourceProvider::Modrinth => "Modrinth",
            ResourceProvider::CurseForge => "CurseForge",
        }
    }

    /// Whether this provider's API client is implemented.
    pub const fn is_available(self) -> bool {
        matches!(self, ResourceProvider::Modrinth)
    }

    /// Parses a persisted provider code.
    pub fn from_code(code: &str) -> Option<ResourceProvider> {
        match code {
            "modrinth" => Some(ResourceProvider::Modrinth),
            "curseforge" => Some(ResourceProvider::CurseForge),
            _ => None,
        }
    }
}
