//! Account authentication for offline and Microsoft device-code flows.
//!
//! Authentication is built on the [`AccountAuthenticator`] strategy trait so each account kind
//! (offline credentials, already-issued Microsoft tokens and the Microsoft device-code flow) is a
//! separate, interchangeable implementation. The Microsoft flow performs:
//! device code -> OAuth token -> Xbox Live -> XSTS -> Minecraft services token -> profile.

mod account;
mod microsoft;
mod resolve;
mod stored;
mod strategy;

pub use account::{LaunchAuth, MicrosoftAuthConfig, auth_for_account};
pub use microsoft::{
    DeviceCodeResponse, MinecraftLoginResponse, MinecraftProfile, MicrosoftAuthenticator,
    MicrosoftSession, MicrosoftTokenResponse, XboxAuthResponse, XboxClaims, XboxDisplayClaims,
};
pub use resolve::resolve_auth;
pub use strategy::{
    AccountAuthenticator, AuthObserver, NoopAuthObserver, OfflineAuthenticator,
};
pub use stored::MicrosoftAccountAuthenticator;
