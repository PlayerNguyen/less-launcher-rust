#![forbid(unsafe_code)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

/// Starts the Less Launcher desktop application.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// Nothing is returned; the process enters the launcher event loop.
///
/// # Examples
///
/// ```rust,ignore
/// main();
/// ```
fn main() {
    less_launcher::run();
}
