//! Public launch model types shared by the worker, session and UI.

mod endpoints;
mod phase;
mod request;
mod snapshot;
mod stage;
mod update;

pub use endpoints::LaunchEndpoints;
pub use phase::{LaunchPhase, STEP_DELAY};
pub use request::LaunchRequest;
pub use snapshot::{
    ProgressSnapshot, format_bytes, format_eta, format_speed,
};
pub use stage::LaunchStage;
pub use update::{LaunchUpdate, LaunchUpdateKind};

pub use less_auth::{LaunchAuth, MicrosoftAuthConfig};
