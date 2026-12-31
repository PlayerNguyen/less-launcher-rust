use std::process::Command;
use std::sync::OnceLock;

/// Detects the OS version string used by Mojang `rules.os.version`.
///
/// # Arguments
///
/// No arguments.
///
/// # Returns
///
/// `Some` containing the detected OS version string when it can be determined, or `None` when
/// detection fails or produces an empty value. The result is cached for the process lifetime.
///
/// # Examples
///
/// ```rust,ignore
/// let version = detect_os_version();
/// ```
pub(super) fn detect_os_version() -> Option<String> {
    static VERSION: OnceLock<Option<String>> = OnceLock::new();
    VERSION
        .get_or_init(|| {
            if cfg!(target_os = "macos") {
                let output = Command::new("sw_vers")
                    .arg("-productVersion")
                    .output()
                    .ok()?;
                let text = String::from_utf8(output.stdout).ok()?;
                let trimmed = text.trim();
                return (!trimmed.is_empty()).then(|| trimmed.to_string());
            }
            if cfg!(target_os = "windows") {
                let output = hidden_command("cmd").args(["/C", "ver"]).output().ok()?;
                let text = String::from_utf8_lossy(&output.stdout);
                let start = text.find("Version ")? + "Version ".len();
                let rest = &text[start..];
                let version: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '.')
                    .collect();
                return (!version.is_empty()).then_some(version);
            }
            std::fs::read_to_string("/proc/sys/kernel/osrelease")
                .ok()
                .map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty())
        })
        .clone()
}

/// Creates a command that does not open a console window on Windows.
///
/// # Arguments
///
/// * `program` - Program name or path to execute.
///
/// # Returns
///
/// A [`Command`] configured with the `CREATE_NO_WINDOW` creation flag.
///
/// # Examples
///
/// ```rust,ignore
/// let command = hidden_command("cmd");
/// ```
#[cfg(windows)]
fn hidden_command(program: &str) -> Command {
    use std::os::windows::process::CommandExt;

    let mut command = Command::new(program);
    // Console-subsystem helpers would otherwise open a console window for the GUI launcher.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

/// Creates a command for non-Windows platforms, where hiding the console is unnecessary.
///
/// # Arguments
///
/// * `program` - Program name or path to execute.
///
/// # Returns
///
/// A plain [`Command`] for the given program.
///
/// # Examples
///
/// ```rust,ignore
/// let command = hidden_command("cmd");
/// ```
#[cfg(not(windows))]
fn hidden_command(program: &str) -> Command {
    Command::new(program)
}
