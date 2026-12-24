use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Os {
    Windows,
    MacOs,
    Linux,
}

impl Os {
    pub const fn rule_name(self) -> &'static str {
        match self {
            Os::Windows => "windows",
            Os::MacOs => "osx",
            Os::Linux => "linux",
        }
    }

    pub fn current() -> Os {
        match std::env::consts::OS {
            "windows" => Os::Windows,
            "macos" => Os::MacOs,
            _ => Os::Linux,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Arch {
    X86,
    X64,
    Arm32,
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

    pub fn current() -> Arch {
        match std::env::consts::ARCH {
            "x86" => Arch::X86,
            "arm" => Arch::Arm32,
            "aarch64" => Arch::Arm64,
            _ => Arch::X64,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Platform {
    pub os: Os,
    pub arch: Arch,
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
    pub fn current() -> Self {
        Platform {
            os: Os::current(),
            arch: Arch::current(),
            os_version: None,
            features: HashMap::new(),
        }
    }

    pub fn new(os: Os, arch: Arch) -> Self {
        Platform {
            os,
            arch,
            os_version: None,
            features: HashMap::new(),
        }
    }

    pub fn windows() -> Self {
        Self::new(Os::Windows, Arch::X64)
    }

    pub fn macos() -> Self {
        Self::new(Os::MacOs, Arch::X64)
    }

    pub fn linux() -> Self {
        Self::new(Os::Linux, Arch::X64)
    }

    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.os_version = Some(version.into());
        self
    }

    pub fn with_feature(mut self, name: impl Into<String>, enabled: bool) -> Self {
        self.features.insert(name.into(), enabled);
        self
    }

    pub fn feature(&self, name: &str) -> bool {
        self.features.get(name).copied().unwrap_or(false)
    }
}
