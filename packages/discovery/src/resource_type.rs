//! Resource categories offered by the Discovery tab.

/// Type of external resource that can be installed for Minecraft.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ResourceType {
    /// Game modifications.
    #[default]
    Mod,
    /// Resource packs.
    Resourcepack,
    /// Data packs.
    Datapack,
    /// Shader packs.
    Shader,
}

impl ResourceType {
    /// All resource types in filter-button order.
    pub const ALL: [ResourceType; 4] = [
        ResourceType::Mod,
        ResourceType::Resourcepack,
        ResourceType::Datapack,
        ResourceType::Shader,
    ];

/// Returns the stable resource type code used in facets and keys.
/// # Arguments
/// No arguments.
/// # Returns
/// A lowercase resource type code.
/// # Examples
/// ```rust,ignore
/// let _ = code();
/// ```
    pub const fn code(self) -> &'static str {
        match self {
            ResourceType::Mod => "mod",
            ResourceType::Resourcepack => "resourcepack",
            ResourceType::Datapack => "datapack",
            ResourceType::Shader => "shader",
        }
    }

/// Returns the instance folder name for installed files of this type.
/// # Arguments
/// No arguments.
/// # Returns
/// The folder name inside the instance game directory.
/// # Examples
/// ```rust,ignore
/// let _ = folder_name();
/// ```
    pub const fn folder_name(self) -> &'static str {
        match self {
            ResourceType::Mod => "mods",
            ResourceType::Resourcepack => "resourcepacks",
            ResourceType::Datapack => "datapacks",
            ResourceType::Shader => "shaderpacks",
        }
    }

/// Parses a resource type code.
/// # Arguments
/// * `code` - Input value.
/// # Returns
/// The matching resource type, or `None` for unknown codes.
/// # Examples
/// ```rust,ignore
/// let _ = from_code(code);
/// ```
    pub fn from_code(code: &str) -> Option<ResourceType> {
        match code {
            "mod" => Some(ResourceType::Mod),
            "resourcepack" => Some(ResourceType::Resourcepack),
            "datapack" => Some(ResourceType::Datapack),
            "shader" => Some(ResourceType::Shader),
            _ => None,
        }
    }
}
