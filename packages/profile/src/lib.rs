#![warn(missing_docs)]

//! Player profiles for Less Launcher.
//!
//! Profiles are persisted as JSON at `<app data>/LessLauncher/profile.json`.
//! Data types live in [`types`]; operations live in [`manager`], [`store`] and [`paths`].

pub mod manager;
pub mod paths;
pub mod store;
pub mod types;

pub use paths::{
    PROFILE_FILE_NAME, app_profile_path, ensure_app_profile, ensure_profile_in, profile_file_in,
};
pub use store::ProfileStore;
pub use types::{Profile, ProfileData, ProfileKind};
