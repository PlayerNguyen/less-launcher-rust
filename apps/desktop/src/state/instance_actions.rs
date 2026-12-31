//! Instance "More" actions dropdown state and folder opening.

use less_core::LogLevel;
use less_i18n::{self as i18n, Key};
use rune::Tx;

use super::{LessState, ToastKind};

impl LessState {
    /// Opens the actions dropdown for an instance anchored to a UI element.
    ///
    /// # Arguments
    ///
    /// * `id` - Instance id whose actions menu is being opened.
    /// * `anchor` - Element key the dropdown is anchored to.
    ///
    /// # Returns
    ///
    /// Nothing is returned; `instance_actions_menu` and `instance_actions_anchor` are updated.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.open_instance_actions_menu("instance-1", "row-instance-1");
    /// ```
    pub fn open_instance_actions_menu(&mut self, id: &str, anchor: &str) {
        self.instance_actions_menu = Some(id.to_string());
        self.instance_actions_anchor = anchor.to_string();
    }

    /// Closes the instance actions dropdown and clears its anchor.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; `instance_actions_menu` is cleared and `instance_actions_anchor` is emptied.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.close_instance_actions_menu();
    /// ```
    pub fn close_instance_actions_menu(&mut self) {
        self.instance_actions_menu = None;
        self.instance_actions_anchor.clear();
    }

    /// Toggles the instance actions dropdown for `id`, reopening it when another instance is open.
    ///
    /// # Arguments
    ///
    /// * `id` - Instance id whose actions menu is toggled.
    /// * `anchor` - Element key used when opening the dropdown.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the menu is closed if already open for `id`, otherwise opened for `id`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.toggle_instance_actions_menu("instance-1", "row-instance-1");
    /// ```
    pub fn toggle_instance_actions_menu(&mut self, id: &str, anchor: &str) {
        if self.instance_actions_menu.as_deref() == Some(id) {
            self.close_instance_actions_menu();
        } else {
            self.open_instance_actions_menu(id, anchor);
        }
    }

    /// Opens the game folder of instance `id`, creating it when missing.
    ///
    /// # Arguments
    ///
    /// * `id` - Instance id whose game folder should be opened.
    /// * `tx` - Rune transaction used to open the folder in the OS file manager and schedule timer wake-ups.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the folder is opened and success or failure is reported through logs and toasts.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.open_instance_folder("instance-1", &mut tx);
    /// ```
    pub fn open_instance_folder(&mut self, id: &str, tx: &mut Tx) {
        let Some(instance) = self.instances.iter().find(|item| item.id == id).cloned() else {
            self.add_log(
                LogLevel::Warn,
                format!("[Instances] Cannot open missing instance folder {id}"),
            );
            return;
        };
        let folder = match self.instance_game_dir(&instance) {
            Ok(folder) => folder,
            Err(error) => {
                self.folder_failure(&instance.name, &error);
                self.arm_timers(tx);
                return;
            }
        };
        if let Err(error) = std::fs::create_dir_all(&folder) {
            self.folder_failure(&instance.name, &error.to_string());
            self.arm_timers(tx);
            return;
        }
        match tx.open_path(&folder) {
            Ok(()) => {
                self.add_log(
                    LogLevel::Info,
                    format!(
                        "[Launcher] Opening instance folder for {}: {}",
                        instance.name,
                        folder.display()
                    ),
                );
                self.toast(i18n::tr(self.lang, Key::HomeFolderToast), ToastKind::Info);
            }
            Err(error) => self.folder_failure(&instance.name, &error.to_string()),
        }
        self.arm_timers(tx);
    }

    /// Reports a failure to open an instance folder via an error log and a warning toast.
    ///
    /// # Arguments
    ///
    /// * `name` - Display name of the instance whose folder failed to open.
    /// * `error` - Error description to include in the log entry and localized toast.
    ///
    /// # Returns
    ///
    /// Nothing is returned; an error log entry and warning toast are appended to the state.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.folder_failure("My World", "permission denied");
    /// ```
    fn folder_failure(&mut self, name: &str, error: &str) {
        let message = i18n::tf(
            self.lang,
            Key::HomeFolderFailed,
            &[("error", error)],
        );
        self.add_log(
            LogLevel::Error,
            format!("[Launcher] Could not open instance folder for {name}: {error}"),
        );
        self.toast(message, ToastKind::Warning);
    }
}
