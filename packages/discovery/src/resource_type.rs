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

    /// Stable code used by Modrinth project_type facets and select/button keys.
    pub const fn code(self) -> &'static str {
        match self {
            ResourceType::Mod => "mod",
            ResourceType::Resourcepack => "resourcepack",
            ResourceType::Datapack => "datapack",
            ResourceType::Shader => "shader",
        }
    }

    /// Folder inside an instance's game directory that receives installed files.
    pub const fn folder_name(self) -> &'static str {
        match self {
            ResourceType::Mod => "mods",
            ResourceType::Resourcepack => "resourcepacks",
            ResourceType::Datapack => "datapacks",
            ResourceType::Shader => "shaderpacks",
        }
    }

    /// Parses a resource type code.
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
