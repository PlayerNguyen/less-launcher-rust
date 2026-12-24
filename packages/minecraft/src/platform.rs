//! Host platform description (OS, architecture, OS version and Mojang launch features).

use std::collections::HashMap;

/// Operating system recognised by Mojang rule files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Os {
    /// Microsoft Windows (`windows`).
    Windows,
    /// Apple macOS (`osx`).
    MacOs,
    /// Linux (`linux`).
    Linux,
}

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

/// CPU architecture recognised by Mojang rule files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Arch {
    /// 32-bit x86 (`x86`).
    X86,
    /// 64-bit x86 (`x86_64`).
    X64,
    /// 32-bit ARM (`arm`).
    Arm32,
    /// 64-bit ARM (`arm64`).
    Arm64,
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

/// Platform snapshot used when evaluating Mojang rules and arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Platform {
    /// Operating system.
    pub os: Os,
    /// CPU architecture.
    pub arch: Arch,
    /// Optional OS version string checked against `rules.os.version`.
    pub os_version: Option<String>,
    /// Mojang launch features (`has_custom_resolution`, `is_demo_user`, ...).
    pub features: HashMap<String, bool>,
}

impl Default for Platform {
    fn default() -> Self {
        Self::current()
    }
}

impl Platform {
    /// Platform matching the machine this code runs on, without OS version or features.
    pub fn current() -> Self {
        Platform {
            os: Os::current(),
            arch: Arch::current(),
            os_version: None,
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
