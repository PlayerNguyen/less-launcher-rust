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
    fn spec(&self) -> &InstanceSpec;

    /// Loader that implements this instance.
    fn loader(&self) -> Loader {
        self.spec().loader
    }

    /// Stable instance id.
    fn id(&self) -> &str {
        &self.spec().id
    }

    /// Display name.
    fn name(&self) -> &str {
        &self.spec().name
    }

    /// Target Minecraft version.
    fn minecraft_version(&self) -> &str {
        &self.spec().minecraft_version
    }

    /// Builds the default filesystem layout for this instance.
    ///
    /// Uses `<root>/instances/<id>` as the game directory and `<root>/natives` for natives
    /// (inherited from [`LaunchPaths::new`]).
    fn default_paths(&self, java: PathBuf, root: &Path) -> LaunchPaths {
        let root = root.to_path_buf();
        let game_dir = root.join("instances").join(&self.spec().id);
        LaunchPaths::new(java, root, game_dir)
    }

    /// Resolves an already-fetched version/profile JSON into libraries, natives and arguments.
    fn resolve_from_details(
        &self,
        details: &VersionDetails,
        platform: &Platform,
    ) -> Result<ResolvedVersion>;

    /// Fetches the version metadata through `api` and resolves it for `platform`.
    ///
    /// Loaders with extra metadata (e.g. a loader profile JSON) override this method.
    fn resolve(&self, api: &MinecraftApi, platform: &Platform) -> Result<ResolvedVersion> {
        let details = api.fetch_version_chain(self.minecraft_version())?;
        self.resolve_from_details(&details, platform)
    }

    /// Builds the Java launch command for an already resolved version.
    fn build_launch(
        &self,
        resolved: &ResolvedVersion,
        options: &LaunchOptions,
    ) -> Result<LaunchCommand> {
        build_launch_command(resolved, options)
    }
}
