//! Loader profile support for the launch flow.
//!
//! Vanilla manifests (and any custom profile JSON reachable through `inheritsFrom`) are resolved
//! by the shared version-chain merger. Fabric/Quilt/Forge/NeoForge installers and patch generation
//! are intentionally staged after vanilla support.

use less_core::Loader;
use less_error::{Error, Result};

/// Validates that the launch worker can resolve `loader` right now.
pub fn ensure_loader_supported(loader: Loader) -> Result<()> {
    match loader {
        Loader::Vanilla => Ok(()),
        other => Err(Error::Unsupported(format!(
            "{other} loader profiles are not implemented yet; use Vanilla or a manifest profile"
        ))),
    }
}

/// Returns the merged Minecraft version id to resolve for a loader when known.
///
/// Vanilla instances store the Minecraft version directly. Loader instances currently store the
/// base Minecraft version too, so this returns it unchanged for future custom profile ids.
pub fn profile_version_id<'a>(instance_version: &'a str, _loader: Loader) -> &'a str {
    instance_version
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanilla_is_supported_and_other_loaders_report_clear_errors() {
        assert!(ensure_loader_supported(Loader::Vanilla).is_ok());
        let err = ensure_loader_supported(Loader::Fabric).unwrap_err();
        assert!(err.to_string().contains("Fabric"));
        assert_eq!(profile_version_id("1.21.4", Loader::Vanilla), "1.21.4");
    }
}
