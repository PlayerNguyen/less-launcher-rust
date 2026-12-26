//! Auto-update state, background jobs and UI actions.

mod actions;
mod apply;
mod check;
mod config;
mod poll;
mod status;

pub use status::{UpdateAvailableInfo, UpdateJob, UpdateJobKind, UpdateJobOutcome, UpdateStatus};
