#![warn(missing_docs)]

//! Launcher configuration package for Less Launcher.
//!
//! Provides the persisted launcher configuration ([`LauncherConfig`]), filesystem layout
//! helpers derived from its root directory, and JSON load/save through [`ConfigStore`].
//!
//! Data types live in [`types`]; behaviour lives in [`config`] and [`store`].

pub mod config;
pub mod store;
pub mod types;

pub use config::{CONFIG_FILE_NAME, DEFAULT_ROOT_DIR};
pub use store::ConfigStore;
pub use types::LauncherConfig;
