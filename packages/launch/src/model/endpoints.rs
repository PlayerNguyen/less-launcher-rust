/// Official-looking endpoints; all are configurable for mirrors and tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchEndpoints {
    pub manifest_url: String,
    pub resources_base_url: String,
    pub libraries_base_url: String,
    /// Mojang's official Java runtime product manifest (`all.json`).
    pub java_runtime_manifest_url: String,
    /// Fallback JRE provider API (Eclipse Adoptium).
    pub adoptium_api_base_url: String,
    /// Fabric Meta API base URL used to resolve loader profiles.
    pub fabric_meta_base_url: String,
    /// Forge Maven repository base URL.
    pub forge_maven_base_url: String,
    /// NeoForge Maven repository base URL.
    pub neoforge_maven_base_url: String,
}

impl Default for LaunchEndpoints {
    /// Creates endpoints pointing at the official Minecraft and loader services.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`LaunchEndpoints`] value populated with the default manifest, resource, library, Java
    /// runtime, Adoptium, Fabric, Forge and NeoForge URLs.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let endpoints = LaunchEndpoints::default();
    /// ```
    fn default() -> Self {
        LaunchEndpoints {
            manifest_url: less_minecraft::endpoints::VERSION_MANIFEST_URL.to_string(),
            resources_base_url: less_minecraft::endpoints::RESOURCES_BASE_URL.to_string(),
            libraries_base_url: less_minecraft::endpoints::LIBRARIES_BASE_URL.to_string(),
            java_runtime_manifest_url:
                "https://piston-meta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json"
                    .to_string(),
            adoptium_api_base_url: less_jre::Adoptium::API_BASE_URL.to_string(),
            fabric_meta_base_url: less_minecraft::fabric::FABRIC_META_BASE_URL.to_string(),
            forge_maven_base_url: less_minecraft::forge_meta::FORGE_MAVEN_BASE_URL.to_string(),
            neoforge_maven_base_url: less_minecraft::neoforge_meta::NEOFORGE_MAVEN_BASE_URL
                .to_string(),
        }
    }
}
