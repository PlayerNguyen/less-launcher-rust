#![warn(missing_docs)]

//! Vanilla Minecraft API resolver for Less Launcher.
//!
//! Mod loaders (Fabric, Quilt, Forge, NeoForge) are intentionally out of scope and will live in
//! their own instance/loader packages.
//!
//! Inspired by [mclauncher-api](https://github.com/tomsik68/mclauncher-api), this crate:
//! - fetches the Mojang version manifest and version metadata
//! - evaluates `rules` for the host OS/arch/features
//! - resolves libraries, natives classifiers, the client jar, asset index and asset objects
//! - builds a ready-to-spawn JVM command line with placeholder substitution
//!
//! All network access goes through [`MinecraftApi`]. Pure resolution functions are available
//! without any I/O for tests and offline tooling.

/// Resolves libraries, natives and downloads for a vanilla version JSON.
pub mod api;
/// Asset index helpers: hashed object URLs and download task planning.
pub mod assets;
/// Well-known Mojang endpoints.
pub mod endpoints;
/// Error types.
pub mod error;
/// Launch command builder and placeholder substitution.
pub mod launch;
/// Maven coordinate parsing.
pub mod maven;
/// Serde models for Mojang JSON documents.
pub mod model;
/// Platform/OS/arch detection and feature flags.
pub mod platform;
/// Version resolution: libraries, natives, downloads and inheritance.
pub mod resolve;
/// Rule evaluation against a platform.
pub mod rules;

pub use api::MinecraftApi;
pub use assets::{asset_object_url, asset_tasks};
pub use error::{Error, Result};
pub use launch::{AuthInfo, LaunchCommand, LaunchOptions, LaunchPaths, build_launch_command};
pub use maven::MavenCoordinate;
pub use model::*;
pub use platform::{Arch, Os, Platform};
pub use resolve::{
    DownloadTask, LibraryKind, ResolvedLibrary, ResolvedVersion, resolve_version,
};
