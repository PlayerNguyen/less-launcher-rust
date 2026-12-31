//! Data types shared by all loader-specific instance implementations.

use less_core::Loader;
use less_error::{Error, Result};

/// Identity and version metadata of a game instance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstanceSpec {
    /// Stable instance id (used for the instance folder and UI keys).
    pub id: String,
    /// Display name shown by the launcher.
    pub name: String,
    /// Target Minecraft version (e.g. `1.21.4`).
    pub minecraft_version: String,
    /// Loader that provides this instance implementation.
    pub loader: Loader,
    /// Optional loader version (for example a Fabric Loader version).
    pub loader_version: Option<String>,
    /// Stable id of the provider that created this instance (e.g. `vanilla`).
    pub provider: String,
}

impl InstanceSpec {
    /// Creates a spec for any loader.
    ///
    /// # Arguments
    ///
    /// * `id` - Stable instance id.
    /// * `name` - Display name shown by the launcher.
    /// * `minecraft_version` - Target Minecraft version.
    /// * `loader` - Loader that provides the instance implementation.
    ///
    /// # Returns
    ///
    /// A new [`InstanceSpec`] with no loader version and a provider derived from the loader label.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let spec = InstanceSpec::new("vanilla-1", "Survival", "1.21.4", Loader::Vanilla);
    /// ```
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        minecraft_version: impl Into<String>,
        loader: Loader,
    ) -> Self {
        InstanceSpec {
            id: id.into(),
            name: name.into(),
            minecraft_version: minecraft_version.into(),
            loader,
            loader_version: None,
            provider: loader.label().to_ascii_lowercase(),
        }
    }

    /// Creates a vanilla instance spec.
    ///
    /// # Arguments
    ///
    /// * `id` - Stable instance id.
    /// * `name` - Display name shown by the launcher.
    /// * `minecraft_version` - Target Minecraft version.
    ///
    /// # Returns
    ///
    /// A new [`InstanceSpec`] configured for [`Loader::Vanilla`].
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let spec = InstanceSpec::vanilla("vanilla-1", "Survival", "1.21.4");
    /// ```
    pub fn vanilla(
        id: impl Into<String>,
        name: impl Into<String>,
        minecraft_version: impl Into<String>,
    ) -> Self {
        Self::new(id, name, minecraft_version, Loader::Vanilla)
    }

    /// Sets the stable provider id that created this spec.
    ///
    /// # Arguments
    ///
    /// * `provider` - Stable provider identifier such as `vanilla` or `fabric`.
    ///
    /// # Returns
    ///
    /// The updated [`InstanceSpec`] with the provider set.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let spec = spec.with_provider("fabric");
    /// ```
    pub fn with_provider(mut self, provider: impl Into<String>) -> Self {
        self.provider = provider.into();
        self
    }

    /// Sets the optional loader version recorded with this spec.
    ///
    /// # Arguments
    ///
    /// * `version` - Optional loader version; blank values are discarded.
    ///
    /// # Returns
    ///
    /// The updated [`InstanceSpec`] with the filtered loader version set.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let spec = spec.with_loader_version(Some("0.16.9".to_string()));
    /// ```
    pub fn with_loader_version(mut self, version: Option<String>) -> Self {
        self.loader_version = version.filter(|value| !value.trim().is_empty());
        self
    }

    /// Checks that id, name, Minecraft version and provider are non-empty.
    ///
    /// Returns [`Error::MissingField`] naming the first empty field.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `Ok(())` when all required fields are non-empty, otherwise the first missing-field error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// spec.validate()?;
    /// ```
    pub fn validate(&self) -> Result<()> {
        if self.id.trim().is_empty() {
            return Err(Error::MissingField("instance id".to_string()));
        }
        if self.name.trim().is_empty() {
            return Err(Error::MissingField("instance name".to_string()));
        }
        if self.minecraft_version.trim().is_empty() {
            return Err(Error::MissingField("minecraft version".to_string()));
        }
        if self.provider.trim().is_empty() {
            return Err(Error::MissingField("instance provider".to_string()));
        }
        Ok(())
    }
}
