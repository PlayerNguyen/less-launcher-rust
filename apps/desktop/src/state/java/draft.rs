//! Java profile draft controls and selection helpers.

use std::path::{Path, PathBuf};

use less_core::{JavaProfile, LogLevel};
use rune::Tx;

use crate::state::LessState;

impl LessState {
    /// Commits the shared Java draft controls into `java_profiles[index]`.
    pub(crate) fn commit_java_draft_to(&mut self, index: usize) {
        let name = self.java_name.text.trim().to_string();
        let path = self.java_path.text.trim().to_string();
        let jvm_args = self.jvm_args.text.clone();
        if let Some(profile) = self.java_profiles.get_mut(index) {
            if !name.is_empty() {
                profile.name = name;
            }
            profile.path = (!path.is_empty()).then_some(path);
            profile.jvm_args = jvm_args;
        }
    }

    /// Commits the draft into the open dialog profile, or the active one when closed.
    pub(crate) fn commit_java_draft(&mut self) {
        let index = self.java_dialog.unwrap_or(self.active_java_profile);
        self.commit_java_draft_to(index);
    }

    /// Updates a Java profile's major version and auto-renames default profile names.
    ///
    /// Returns the new name when it was renamed.
    pub(crate) fn assign_java_major(&mut self, target: usize, major: u32) -> Option<String> {
        let profile = self.java_profiles.get_mut(target)?;
        profile.major = major;
        if profile.name.trim().is_empty() || profile.name.starts_with("Java profile") {
            profile.name = format!("Java {major}");
            Some(profile.name.clone())
        } else {
            None
        }
    }

    /// Loads a Java profile into the shared draft controls.
    pub(crate) fn load_java_draft(&mut self, index: usize) {
        let Some(profile) = self.java_profiles.get(index) else {
            return;
        };
        let name = profile.name.clone();
        let path = profile.path.clone().unwrap_or_default();
        let jvm_args = profile.jvm_args.clone();
        self.java_name.replace_text(name);
        self.java_path.replace_text(path);
        self.jvm_args.replace_text(jvm_args);
    }

    /// Returns `true` when the Java profile points to an existing executable file.
    pub fn java_profile_installed(profile: &JavaProfile) -> bool {
        profile
            .path
            .as_deref()
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .is_some_and(|path| Path::new(path).is_file())
    }


    ///
    /// Uses an already-downloaded runtime from app data automatically when one matches.
    pub fn set_java_profile_major(&mut self, index: usize, major: u32, tx: &mut Tx) {
        if index >= self.java_profiles.len() {
            return;
        }
        self.commit_java_draft_to(index);
        let downloaded = less_jre::scan_java_roots(std::slice::from_ref(&self.jre_install_root()));
        if let Some(profile) = self.java_profiles.get_mut(index)
            && !LessState::java_profile_installed(profile)
            && let Some(installation) = downloaded
                .into_iter()
                .find(|item| item.major == Some(major))
        {
            profile.path = Some(installation.executable.to_string_lossy().into_owned());
        }
        self.assign_java_major(index, major);
        if self.java_dialog == Some(index)
            && let Some(profile) = self.java_profiles.get(index)
        {
            let name = profile.name.clone();
            let path = profile.path.clone().unwrap_or_default();
            self.java_name.replace_text(name);
            self.java_path.replace_text(path);
        } else {
            self.load_java_draft(self.active_java_profile);
        }
        self.sync_active_settings();
        self.persist_profiles();
        self.arm_timers(tx);
    }

    /// Applies a Java executable chosen from the native file picker.
    pub fn set_java_path_from_picker(&mut self, path: PathBuf, tx: &mut Tx) {
        let detected_major = path
            .parent()
            .and_then(|bin| bin.parent())
            .and_then(less_jre::inspect_java_home)
            .and_then(|installation| installation.major);
        let path = path.to_string_lossy().into_owned();
        self.java_path.replace_text(path.clone());
        self.commit_java_draft();
        let target = self.java_dialog.unwrap_or(self.active_java_profile);
        if let Some(major) = detected_major {
            if let Some(name) = self.assign_java_major(target, major)
                && self.java_dialog == Some(target)
            {
                self.java_name.replace_text(name);
            }
        }
        self.sync_active_settings();
        self.persist_profiles();
        self.add_log(
            LogLevel::Info,
            format!("[Settings] Selected Java executable {path}"),
        );
        self.arm_timers(tx);
    }

}
