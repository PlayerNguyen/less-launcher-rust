//! Platform helpers: OS/architecture detection and feature flags.

use std::collections::HashMap;
use std::sync::OnceLock;

pub use crate::types::{Arch, Os, Platform};

impl Os {
    /// Name used in Mojang JSON rules (`windows`, `osx`, `linux`).
    pub const fn rule_name(self) -> &'static str {
        match self {
            Os::Windows => "windows",
            Os::MacOs => "osx",
            Os::Linux => "linux",
        }
    }

    /// Detects the OS this crate was compiled for.
    pub fn current() -> Os {
        match std::env::consts::OS {
            "windows" => Os::Windows,
            "macos" => Os::MacOs,
            _ => Os::Linux,
        }
    }
}

impl Arch {
    /// `os.arch` value used in Mojang version JSON rules.
    pub const fn rule_name(self) -> &'static str {
        match self {
            Arch::X86 => "x86",
            Arch::X64 => "x86_64",
            Arch::Arm32 => "arm",
            Arch::Arm64 => "arm64",
        }
    }

    /// Bits used inside native classifier templates such as `natives-windows-${arch}`.
    pub const fn bits(self) -> &'static str {
        match self {
            Arch::X86 | Arch::Arm32 => "32",
            Arch::X64 | Arch::Arm64 => "64",
        }
    }

    /// Detects the architecture this crate was compiled for.
    pub fn current() -> Arch {
        match std::env::consts::ARCH {
            "x86" => Arch::X86,
            "arm" => Arch::Arm32,
            "aarch64" => Arch::Arm64,
            _ => Arch::X64,
        }
    }
}

fn detect_os_version() -> Option<String> {
    static VERSION: OnceLock<Option<String>> = OnceLock::new();
    VERSION
        .get_or_init(|| {
            if cfg!(target_os = "macos") {
                let output = std::process::Command::new("sw_vers")
                    .arg("-productVersion")
                    .output()
                    .ok()?;
                let text = String::from_utf8(output.stdout).ok()?;
                let trimmed = text.trim();
                return (!trimmed.is_empty()).then(|| trimmed.to_string());
            }
            if cfg!(target_os = "windows") {
                let output = std::process::Command::new("cmd")
                    .args(["/C", "ver"])
                    .output()
                    .ok()?;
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

impl Default for Platform {
    fn default() -> Self {
        Self::current()
    }
}

impl Platform {
    /// Platform matching the machine this code runs on, including the detected OS version when
    /// available and no launch features enabled.
    pub fn current() -> Self {
        Platform {
            os: Os::current(),
            arch: Arch::current(),
            os_version: detect_os_version(),
            features: HashMap::new(),
        }
    }

    /// Builds a platform with the given OS and architecture and no features.
    pub fn new(os: Os, arch: Arch) -> Self {
        Platform {
            os,
            arch,
            os_version: None,
            features: HashMap::new(),
        }
    }

    /// Shorthand for Windows x86_64.
    pub fn windows() -> Self {
        Self::new(Os::Windows, Arch::X64)
    }

    /// Shorthand for macOS x86_64.
    pub fn macos() -> Self {
        Self::new(Os::MacOs, Arch::X64)
    }

    /// Shorthand for Linux x86_64.
    pub fn linux() -> Self {
        Self::new(Os::Linux, Arch::X64)
    }

    /// Sets the OS version string used by `rules.os.version`.
    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.os_version = Some(version.into());
        self
    }

    /// Enables or disables a Mojang feature flag.
    pub fn with_feature(mut self, name: impl Into<String>, enabled: bool) -> Self {
        self.features.insert(name.into(), enabled);
        self
    }

    /// Returns whether a feature flag is enabled (missing flags are `false`).
    pub fn feature(&self, name: &str) -> bool {
        self.features.get(name).copied().unwrap_or(false)
    }
}
