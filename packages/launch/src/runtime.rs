//! Java runtime resolution and installation under `<root>/runtime`.
//!
//! The launcher first uses the active profile's Java executable when it matches the required
//! major version, then an installed runtime of that major, and finally downloads the official
//! Mojang runtime component (`javaVersion.component`, e.g. `java-runtime-epsilon` for Java 25)
//! into `<root>/runtime/<component>`. If the official runtime manifest has no matching entry,
//! or fails, an Adoptium JRE download is attempted as a fallback.

mod adoptium;
mod candidates;
mod install;
mod java;
mod links;
mod manifest;
mod official;
mod resolve;
mod selection;
mod types;

/// Marker written after a complete official runtime installation.
pub(super) const COMPLETE_MARKER: &str = ".less-runtime-complete";

pub use java::ensure_java_executable;
pub use resolve::resolve_java_runtime;

#[cfg(test)]
#[path = "test_runtime.rs"]
mod tests;
