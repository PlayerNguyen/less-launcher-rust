use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use less_error::{Error, Result};

use crate::safe_join;

static SCRATCH_SEQ: AtomicU64 = AtomicU64::new(0);

/// Resolved LessLauncher data layout rooted at the shared AppData directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppPaths {
    root: PathBuf,
}

impl AppPaths {
    /// Resolves the root (or uses `override_root`) and ensures the standard layout exists and is
    /// writable.
    ///
    /// The returned error clearly names the unwritable path instead of falling back to another
    /// directory.
    pub fn resolve(override_root: Option<&Path>) -> Result<Self> {
        let root = match override_root {
            Some(root) => root.to_path_buf(),
            None => less_core::app_data_dir()?,
        };
        Self::from_root(root)
    }

    /// Creates and validates the standard layout under `root`.
    pub fn from_root(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        less_core::ensure_app_data_layout(&root)?;
        Ok(AppPaths { root })
    }

    /// Root `LessLauncher` directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// `<root>/versions`.
    pub fn versions_dir(&self) -> PathBuf {
        self.root.join("versions")
    }

    /// `<root>/libraries`.
    pub fn libraries_dir(&self) -> PathBuf {
        self.root.join("libraries")
    }

    /// `<root>/assets`.
    pub fn assets_dir(&self) -> PathBuf {
        self.root.join("assets")
    }

    /// `<root>/runtime`.
    pub fn runtime_dir(&self) -> PathBuf {
        self.root.join("runtime")
    }

    /// `<root>/instances`.
    pub fn instances_dir(&self) -> PathBuf {
        self.root.join("instances")
    }

    /// `<root>/cache/tmp`.
    pub fn cache_tmp_dir(&self) -> PathBuf {
        self.root.join("cache").join("tmp")
    }

    /// `<root>/logs`.
    pub fn logs_dir(&self) -> PathBuf {
        self.root.join("logs")
    }

    /// Per-instance working directory (`<root>/instances/<instance_id>`).
    pub fn game_dir(&self, instance_id: &str) -> Result<PathBuf> {
        let path = safe_join(&self.instances_dir(), instance_id)?;
        if path == self.instances_dir() {
            return Err(Error::InvalidInput(format!(
                "invalid instance id for game directory: {instance_id}"
            )));
        }
        Ok(path)
    }

    /// Per-instance natives directory (`<root>/instances/<instance_id>/natives`).
    pub fn natives_dir(&self, instance_id: &str) -> Result<PathBuf> {
        Ok(self.game_dir(instance_id)?.join("natives"))
    }

    /// Runtime install directory for a provider and Java major version.
    pub fn runtime_install_dir(&self, provider_id: &str, major: u32) -> Result<PathBuf> {
        let provider = safe_join(&self.runtime_dir(), provider_id)?;
        Ok(provider.join(format!("java-{major}")))
    }

    /// Creates a unique scratch path under `<root>/cache/tmp`.
    pub fn scratch_path(&self, prefix: &str) -> PathBuf {
        let seq = SCRATCH_SEQ.fetch_add(1, Ordering::Relaxed);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let safe_prefix: String = prefix
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();
        self.cache_tmp_dir().join(format!(
            "{safe_prefix}-{}-{stamp}-{seq}",
            std::process::id()
        ))
    }

    /// Ensures a parent directory exists for a file under this root.
    pub fn ensure_parent(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "test_app_paths.rs"]
mod tests;
