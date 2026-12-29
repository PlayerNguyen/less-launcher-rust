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
//!
//! Data types (structs, enums and aliases) live in [`types`]; errors come from the shared
//! `less-error` crate and behaviour lives in the domain modules listed below.

/// Synchronous HTTP client for Mojang's vanilla launcher metadata APIs.
pub mod api;
/// Asset index helpers: hashed object URLs and download task planning.
pub mod assets;
/// Well-known Mojang endpoints.
pub mod endpoints;
/// Fabric Meta API helpers.
pub mod fabric;
/// Forge Maven metadata and installer URLs.
pub mod forge_meta;
/// Shared Maven metadata helpers for loaders.
pub mod loader_meta;
/// NeoForge Maven metadata and installer URLs.
pub mod neoforge_meta;
mod neoforge_versions;
/// Launch command builder and placeholder substitution.
pub mod launch;
/// Maven coordinate parsing.
pub mod maven;
/// Platform/OS/arch detection and feature flags.
pub mod platform;
/// Version resolution: libraries, natives, downloads and inheritance.
pub mod resolve;
/// Rule evaluation against a platform.
pub mod rules;
/// Data types and DTOs used across the crate.
pub mod types;

pub use assets::{asset_object_url, asset_tasks, asset_tasks_with_base};
pub use launch::build_launch_command;
pub use less_error::{Error, Result};
pub use resolve::resolve_version;
pub use types::*;
