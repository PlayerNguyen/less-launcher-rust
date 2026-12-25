//! Instance "More" actions dropdown state and folder opening.

use less_core::LogLevel;
use less_i18n::{self as i18n, Key};
use rune::Tx;

use super::{LessState, ToastKind};

impl LessState {
    pub fn open_instance_actions_menu(&mut self, id: &str, anchor: &str) {
        self.instance_actions_menu = Some(id.to_string());
        self.instance_actions_anchor = anchor.to_string();
    }

    pub fn close_instance_actions_menu(&mut self) {
        self.instance_actions_menu = None;
        self.instance_actions_anchor.clear();
    }

    pub fn toggle_instance_actions_menu(&mut self, id: &str, anchor: &str) {
        if self.instance_actions_menu.as_deref() == Some(id) {
            self.close_instance_actions_menu();
        } else {
            self.open_instance_actions_menu(id, anchor);
        }
    }

    /// Opens the game folder of instance `id`, creating it when missing.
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
