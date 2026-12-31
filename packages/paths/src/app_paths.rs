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
    ///
    /// # Arguments
    ///
    /// * `override_root` - Optional explicit LessLauncher root; defaults to the shared app data dir.
    ///
    /// # Returns
    ///
    /// Validated [`AppPaths`], or an error when the app data directory cannot be resolved or
    /// prepared.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let paths = AppPaths::resolve(None)?;
    /// ```
    pub fn resolve(override_root: Option<&Path>) -> Result<Self> {
        let root = match override_root {
            Some(root) => root.to_path_buf(),
            None => less_core::app_data_dir()?,
        };
        Self::from_root(root)
    }

    /// Creates and validates the standard layout under `root`.
    ///
    /// # Arguments
    ///
    /// * `root` - Directory to use as the LessLauncher data root.
    ///
    /// # Returns
    ///
    /// [`AppPaths`] rooted at `root`, or an error when the standard layout cannot be created.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let paths = AppPaths::from_root("/tmp/LessLauncher")?;
    /// ```
    pub fn from_root(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        less_core::ensure_app_data_layout(&root)?;
        Ok(AppPaths { root })
    }

    /// Root `LessLauncher` directory.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// The root directory path.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let root = paths.root();
    /// ```
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// `<root>/versions`.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// The version metadata directory path.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let dir = paths.versions_dir();
    /// ```
    pub fn versions_dir(&self) -> PathBuf {
        self.root.join("versions")
    }

    /// `<root>/libraries`.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// The shared libraries directory path.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let dir = paths.libraries_dir();
    /// ```
    pub fn libraries_dir(&self) -> PathBuf {
        self.root.join("libraries")
    }

    /// `<root>/assets`.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// The game assets directory path.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let dir = paths.assets_dir();
    /// ```
    pub fn assets_dir(&self) -> PathBuf {
        self.root.join("assets")
    }

    /// `<root>/runtime`.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// The managed Java runtime directory path.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let dir = paths.runtime_dir();
    /// ```
    pub fn runtime_dir(&self) -> PathBuf {
        self.root.join("runtime")
    }

    /// `<root>/instances`.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// The per-instance data parent directory path.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let dir = paths.instances_dir();
    /// ```
    pub fn instances_dir(&self) -> PathBuf {
        self.root.join("instances")
    }

    /// `<root>/cache/tmp`.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// The temporary scratch/cache directory path.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let dir = paths.cache_tmp_dir();
    /// ```
    pub fn cache_tmp_dir(&self) -> PathBuf {
        self.root.join("cache").join("tmp")
    }

    /// `<root>/logs`.
    ///
    /// # Arguments
    ///
    /// No arguments beyond `self`.
    ///
    /// # Returns
    ///
    /// The launcher log directory path.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let dir = paths.logs_dir();
    /// ```
    pub fn logs_dir(&self) -> PathBuf {
        self.root.join("logs")
    }

    /// Per-instance working directory (`<root>/instances/<instance_id>`).
    ///
    /// # Arguments
    ///
    /// * `instance_id` - Safe instance identifier (no separators or traversal components).
    ///
    /// # Returns
    ///
    /// The instance game directory path, or `Error::InvalidInput` for an unsafe id.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let dir = paths.game_dir("vanilla-1")?;
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `instance_id` - Safe instance identifier.
    ///
    /// # Returns
    ///
    /// The instance natives extraction directory, or `Error::InvalidInput` for an unsafe id.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let dir = paths.natives_dir("vanilla-1")?;
    /// ```
    pub fn natives_dir(&self, instance_id: &str) -> Result<PathBuf> {
        Ok(self.game_dir(instance_id)?.join("natives"))
    }

    /// Runtime install directory for a provider and Java major version.
    ///
    /// # Arguments
    ///
    /// * `provider_id` - Safe runtime provider identifier.
    /// * `major` - Java major version number, for example `21`.
    ///
    /// # Returns
    ///
    /// The `<root>/runtime/<provider>/java-<major>` directory, or `Error::InvalidInput` for an
    /// unsafe provider id.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let dir = paths.runtime_install_dir("adoptium", 21)?;
    /// ```
    pub fn runtime_install_dir(&self, provider_id: &str, major: u32) -> Result<PathBuf> {
        let provider = safe_join(&self.runtime_dir(), provider_id)?;
        Ok(provider.join(format!("java-{major}")))
    }

    /// Creates a unique scratch path under `<root>/cache/tmp`.
    ///
    /// # Arguments
    ///
    /// * `prefix` - Human-readable prefix; unsafe characters are replaced with `_`.
    ///
    /// # Returns
    ///
    /// A unique path incorporating the prefix, process id, timestamp and sequence number.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let scratch = paths.scratch_path("download");
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `path` - Target file path whose parent directory should be created.
    ///
    /// # Returns
    ///
    /// `Ok(())` when the parent exists or was created, otherwise an I/O error.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// paths.ensure_parent(&paths.logs_dir().join("launcher.log"))?;
    /// ```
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
