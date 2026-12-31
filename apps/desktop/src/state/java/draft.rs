//! Java profile draft controls and selection helpers.

use std::path::{Path, PathBuf};

use less_core::{JavaProfile, LogLevel};
use rune::Tx;

use crate::state::LessState;

impl LessState {
    /// Commits the shared Java draft controls into `java_profiles[index]`.
    ///
    /// # Arguments
    ///
    /// * `index` - Zero-based index of the Java profile to update; out-of-range values are
    ///   ignored.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the profile's name, path and JVM args are updated from the draft
    /// controls, preserving the existing name when the draft name is blank.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.commit_java_draft_to(0);
    /// ```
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
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the shared draft controls are written into either the Java profile
    /// currently open in the dialog or the active Java profile.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.commit_java_draft();
    /// ```
    pub(crate) fn commit_java_draft(&mut self) {
        let index = self.java_dialog.unwrap_or(self.active_java_profile);
        self.commit_java_draft_to(index);
    }

    /// Updates a Java profile's major version and auto-renames default profile names.
    ///
    /// Returns the new name when it was renamed.
    ///
    /// # Arguments
    ///
    /// * `target` - Zero-based index of the Java profile to update.
    /// * `major` - Java major version to store on the profile.
    ///
    /// # Returns
    ///
    /// `Some(name)` with the generated `Java <major>` name when the profile had a blank or
    /// default `Java profile...` name, `None` when the profile kept its custom name, or `None`
    /// when `target` is out of range.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let renamed = state.assign_java_major(0, 21);
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `index` - Zero-based index of the Java profile to load; out-of-range values leave the
    ///   draft controls unchanged.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the name, path and JVM arguments controls are filled from the
    /// profile.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.load_java_draft(0);
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `profile` - Java profile whose optional executable path is checked on disk.
    ///
    /// # Returns
    ///
    /// `true` when the profile has a non-blank path that refers to an existing file, otherwise
    /// `false`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let installed = LessState::java_profile_installed(&profile);
    /// ```
    pub fn java_profile_installed(profile: &JavaProfile) -> bool {
        profile
            .path
            .as_deref()
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .is_some_and(|path| Path::new(path).is_file())
    }


    /// Updates a Java profile's major version and selects a matching downloaded runtime.
    ///
    /// Uses an already-downloaded runtime from app data automatically when one matches.
    ///
    /// # Arguments
    ///
    /// * `index` - Zero-based index of the Java profile to update; out-of-range values are
    ///   ignored.
    /// * `major` - Java major version to select for the profile.
    /// * `tx` - Mutable Rune transaction used to arm launcher timers after updating.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the major version is assigned, a matching installed JRE may set the
    /// profile path, settings are synced and persisted, and draft controls are refreshed.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.set_java_profile_major(0, 21, &mut tx);
    /// ```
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
    ///
    /// # Arguments
    ///
    /// * `path` - Filesystem path to the selected Java executable.
    /// * `tx` - Mutable Rune transaction used to arm launcher timers after updating.
    ///
    /// # Returns
    ///
    /// Nothing is returned; the draft path is updated, the profile is committed, a detected
    /// major version may rename it, and settings are synced and persisted.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// state.set_java_path_from_picker(PathBuf::from("/usr/bin/java"), &mut tx);
    /// ```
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
