#![warn(missing_docs)]

//! Concrete instance implementations for Less Launcher.
//!
//! This package is the launcher-facing abstraction over game instances. Every loader
//! (Vanilla today; Fabric, Quilt, Forge, NeoForge later) implements [`LoaderInstance`] so the
//! launcher can present loader options and use them interchangeably.
//!
//! - [`VanillaInstance`] is the concrete implementation for vanilla Minecraft, backed by
//!   `less-minecraft`.
//! - [`available_loaders`] and [`is_loader_supported`] describe which loader options the launcher
//!   can offer right now.
//! - [`create_instance`] builds the right concrete instance from an [`InstanceSpec`].

pub mod factory;
pub mod instance;
pub mod types;
pub mod vanilla;

pub use factory::{available_loaders, create_instance, is_loader_supported};
pub use instance::LoaderInstance;
pub use types::InstanceSpec;
pub use vanilla::VanillaInstance;
