//! AppData, instance folder and JRE install path resolution.

use std::path::PathBuf;

use crate::state::LessState;

impl LessState {
    /// Resolves the shared AppData root, honouring test/dev override.
    pub fn app_data_root(&self) -> std::result::Result<PathBuf, String> {
        match &self.launch_data_root {
            Some(root) => Ok(root.clone()),
            None => less_core::app_data_dir().map_err(|err| {
                format!("Cannot resolve LessLauncher AppData directory: {err}")
            }),
        }
    }

    /// Resolved per-instance game folder (`<AppData>/instances/<instance_id>`).
    pub fn instance_game_dir(
        &self,
        instance: &less_core::Instance,
    ) -> std::result::Result<PathBuf, String> {
        let root = self.app_data_root()?;
        less_launch::safe_join(&root.join("instances"), &instance.id)
            .map_err(|err| format!("invalid instance folder: {err}"))
    }

    /// Directory where downloaded JREs are installed (`<root>/runtime/jre`).
    ///
    /// Never silently falls back to the system temp directory. If the root cannot be resolved
    /// this returns an empty path so callers/UI do not perform unexpected writes.
    pub fn jre_install_root(&self) -> PathBuf {
        self.app_data_root()
            .map(|root| root.join("runtime").join("jre"))
            .unwrap_or_default()
    }

}
