//! Loader-agnostic instance abstraction implemented by every concrete loader.

use std::path::{Path, PathBuf};

use less_core::Loader;
use less_error::Result;
use less_minecraft::{
    LaunchCommand, LaunchOptions, LaunchPaths, MinecraftApi, Platform, ResolvedVersion,
    VersionDetails, build_launch_command,
};

use crate::types::InstanceSpec;

/// Behaviour shared by every instance implementation (Vanilla, Fabric, Quilt, ...).
///
/// The launcher uses this trait so it can offer loader choices and resolve/launch any instance
/// the same way without knowing which concrete loader is behind it.
pub trait LoaderInstance {
    /// Identity and version metadata of the instance.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A reference to the instance specification owned by this implementation.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let spec = instance.spec();
    /// println!("{}", spec.name);
    /// ```
    fn spec(&self) -> &InstanceSpec;

    /// Loader that implements this instance.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The loader recorded in the instance specification.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let loader = instance.loader();
    /// ```
    fn loader(&self) -> Loader {
        self.spec().loader
    }

    /// Stable instance id.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The stable instance id as a string slice.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let id = instance.id();
    /// ```
    fn id(&self) -> &str {
        &self.spec().id
    }

    /// Display name.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The human-readable display name as a string slice.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let name = instance.name();
    /// ```
    fn name(&self) -> &str {
        &self.spec().name
    }

    /// Target Minecraft version.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The target Minecraft version string (for example `1.21.4`).
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let version = instance.minecraft_version();
    /// ```
    fn minecraft_version(&self) -> &str {
        &self.spec().minecraft_version
    }

    /// Builds the default filesystem layout for this instance.
    ///
    /// Uses `<root>/instances/<id>` as the game directory and `<root>/natives` for natives
    /// (inherited from [`LaunchPaths::new`]).
    ///
    /// # Arguments
    ///
    /// * `java` - Path to the Java executable used to launch the instance.
    /// * `root` - Launcher root directory under which instance data is stored.
    ///
    /// # Returns
    ///
    /// The resolved launch paths for this instance.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let paths = instance.default_paths(PathBuf::from("/usr/bin/java"), Path::new("/data"));
    /// ```
    fn default_paths(&self, java: PathBuf, root: &Path) -> LaunchPaths {
        let root = root.to_path_buf();
        let game_dir = root.join("instances").join(&self.spec().id);
        LaunchPaths::new(java, root, game_dir)
    }

    /// Resolves an already-fetched version/profile JSON into libraries, natives and arguments.
    ///
    /// # Arguments
    ///
    /// * `details` - Fetched version details including inherited profile metadata.
    /// * `platform` - Target platform used to select platform-specific libraries and natives.
    ///
    /// # Returns
    ///
    /// The resolved version or an error if the metadata cannot be resolved.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let resolved = instance.resolve_from_details(&details, &platform)?;
    /// ```
    fn resolve_from_details(
        &self,
        details: &VersionDetails,
        platform: &Platform,
    ) -> Result<ResolvedVersion>;

    /// Fetches the version metadata through `api` and resolves it for `platform`.
    ///
    /// Loaders with extra metadata (e.g. a loader profile JSON) override this method.
    ///
    /// # Arguments
    ///
    /// * `api` - Minecraft API client used to fetch version metadata.
    /// * `platform` - Target platform used to resolve libraries and natives.
    ///
    /// # Returns
    ///
    /// The resolved version or an error if fetching or resolution fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let resolved = instance.resolve(&api, &platform)?;
    /// ```
    fn resolve(&self, api: &MinecraftApi, platform: &Platform) -> Result<ResolvedVersion> {
        let details = api.fetch_version_chain(self.minecraft_version())?;
        self.resolve_from_details(&details, platform)
    }

    /// Builds the Java launch command for an already resolved version.
    ///
    /// # Arguments
    ///
    /// * `resolved` - Resolved version containing classpath, natives and arguments.
    /// * `options` - Launch options such as player name, memory and auth details.
    ///
    /// # Returns
    ///
    /// The constructed launch command or an error if the command cannot be built.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let command = instance.build_launch(&resolved, &options)?;
    /// ```
    fn build_launch(
        &self,
        resolved: &ResolvedVersion,
        options: &LaunchOptions,
    ) -> Result<LaunchCommand> {
        build_launch_command(resolved, options)
    }
}
