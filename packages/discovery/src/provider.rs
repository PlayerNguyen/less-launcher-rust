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

/// Returns the stable provider code used in option values.
/// # Arguments
/// No arguments.
/// # Returns
/// A lowercase provider code.
/// # Examples
/// ```rust,ignore
/// let _ = code();
/// ```
    pub const fn code(self) -> &'static str {
        match self {
            ResourceProvider::Modrinth => "modrinth",
            ResourceProvider::CurseForge => "curseforge",
        }
    }

/// Returns the human-readable provider label.
/// # Arguments
/// No arguments.
/// # Returns
/// The provider display name.
/// # Examples
/// ```rust,ignore
/// let _ = label();
/// ```
    pub const fn label(self) -> &'static str {
        match self {
            ResourceProvider::Modrinth => "Modrinth",
            ResourceProvider::CurseForge => "CurseForge",
        }
    }

/// Reports whether the provider API client is implemented.
/// # Arguments
/// No arguments.
/// # Returns
/// `true` for Modrinth and `false` for the planned CurseForge provider.
/// # Examples
/// ```rust,ignore
/// let _ = is_available();
/// ```
    pub const fn is_available(self) -> bool {
        matches!(self, ResourceProvider::Modrinth)
    }

/// Parses a persisted resource provider code.
/// # Arguments
/// * `code` - Input value.
/// # Returns
/// The matching provider, or `None` for unknown codes.
/// # Examples
/// ```rust,ignore
/// let _ = from_code(code);
/// ```
    pub fn from_code(code: &str) -> Option<ResourceProvider> {
        match code {
            "modrinth" => Some(ResourceProvider::Modrinth),
            "curseforge" => Some(ResourceProvider::CurseForge),
            _ => None,
        }
    }
}
