#![warn(missing_docs)]

//! Concrete instance implementations and creation providers for Less Launcher.
//!
//! This package is the launcher-facing abstraction over game instances:
//!
//! - [`InstanceProvider`] and [`InstanceWizard`] describe how the launcher creates instances.
//!   Every provider exposes its own wizard argument inputs and validates them.
//! - [`VanillaMinecraftInstanceProvider`] is the provider for vanilla Minecraft releases; its
//!   wizard lets the player pick a Minecraft version. Fabric and NeoForge are not supported yet.
//! - [`available_providers`] and [`find_provider`] expose the registered providers.
//! - [`InstanceSpec`] and [`LoaderInstance`] back concrete loader implementations such as
//!   [`VanillaInstance`], created from a spec through [`create_instance`].

pub mod fabric;
pub mod fabric_provider;
pub mod factory;
pub mod instance;
pub mod modded_instance;
pub mod modded_providers;
pub mod modded_provider;
pub mod provider;
pub mod types;
pub mod vanilla;
pub mod vanilla_provider;

pub use fabric::FabricInstance;
pub use fabric_provider::{
    ARG_FABRIC_LOADER_VERSION, FABRIC_PROVIDER_ID, FabricInstanceProvider,
};
pub use modded_instance::ModdedInstance;
pub use modded_providers::{
    ARG_FORGE_LOADER_VERSION, ARG_NEOFORGE_LOADER_VERSION, FORGE_PROVIDER_ID,
    ForgeInstanceProvider, NEOFORGE_PROVIDER_ID, NeoForgeInstanceProvider,
};
pub use factory::{available_loaders, create_instance, is_loader_supported};
pub use instance::LoaderInstance;
pub use provider::{
    InstanceProvider, InstanceWizard, WizardArgument, WizardArgumentKind, WizardOption,
    WizardValues, available_providers, create_instance_spec, find_provider,
};
pub use types::InstanceSpec;
pub use vanilla::VanillaInstance;
pub use vanilla_provider::{
    ARG_INSTANCE_NAME, ARG_MINECRAFT_VERSION, DEFAULT_MINECRAFT_VERSION, INSTANCE_NAME_ADJECTIVES,
    INSTANCE_NAME_NOUNS, MINECRAFT_VERSIONS, VANILLA_PROVIDER_ID, VanillaMinecraftInstanceProvider,
    random_instance_name,
};
