#![warn(missing_docs)]

//! Launcher configuration package for Less Launcher.
//!
//! Provides the persisted launcher configuration ([`LauncherConfig`]), filesystem layout
//! helpers derived from its root directory, and JSON load/save through [`ConfigStore`].
//!
//! Data types live in [`types`]; behaviour lives in [`config`], [`store`] and [`app_data`].

pub mod app_data;
pub mod config;
pub mod store;
pub mod types;

pub use app_data::{
    APP_DATA_DIR_ENV, APP_DIR_NAME, app_data_dir, ensure_app_config, ensure_app_data_dir,
    ensure_config_in, resolve_app_data_dir,
};
pub use config::{CONFIG_FILE_NAME, DEFAULT_ROOT_DIR};
pub use less_core::ensure_app_data_layout;
pub use store::{ConfigStore, read_json_file, write_json_file};
pub use types::{AppPlatform, LauncherConfig, UpdatePrefs};
