//! AppData, instance folder and JRE install path resolution.

use std::path::PathBuf;

use crate::state::LessState;

impl LessState {
    /// Resolves the shared AppData root, honouring test/dev override.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `Ok(PathBuf)` with the override or platform AppData directory, or `Err(String)` with a
    /// user-facing message when the directory cannot be resolved.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let root = state.app_data_root()?;
    /// ```
    pub fn app_data_root(&self) -> std::result::Result<PathBuf, String> {
        match &self.launch_data_root {
            Some(root) => Ok(root.clone()),
            None => less_core::app_data_dir().map_err(|err| {
                format!("Cannot resolve LessLauncher AppData directory: {err}")
            }),
        }
    }

    /// Resolved per-instance game folder (`<AppData>/instances/<instance_id>`).
    ///
    /// # Arguments
    ///
    /// * `instance` - Instance whose `id` is joined under the AppData `instances` directory.
    ///
    /// # Returns
    ///
    /// `Ok(PathBuf)` with the safe instance directory, or `Err(String)` when AppData cannot be
    /// resolved or the instance id is not a safe path component.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let dir = state.instance_game_dir(&instance)?;
    /// ```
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
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `PathBuf` pointing to `<AppData>/runtime/jre`, or an empty `PathBuf` when AppData cannot
    /// be resolved.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let install_root = state.jre_install_root();
    /// ```
    pub fn jre_install_root(&self) -> PathBuf {
        self.app_data_root()
            .map(|root| root.join("runtime").join("jre"))
            .unwrap_or_default()
    }

}
