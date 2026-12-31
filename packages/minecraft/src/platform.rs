//! Platform helpers: OS/architecture detection and feature flags.

use std::collections::HashMap;

pub use crate::types::{Arch, Os, Platform};

mod version;

impl Os {
    /// Name used in Mojang JSON rules (`windows`, `osx`, `linux`).
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The Mojang rule name for this operating system.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let name = less_minecraft::Os::Windows.rule_name();
    /// assert_eq!(name, "windows");
    /// ```
    pub const fn rule_name(self) -> &'static str {
        match self {
            Os::Windows => "windows",
            Os::MacOs => "osx",
            Os::Linux => "linux",
        }
    }

    /// Detects the OS this crate was compiled for.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The [`Os`] matching the compile target, defaulting to Linux for unknown values.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let os = less_minecraft::Os::current();
    /// ```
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
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The Mojang architecture rule name (`x86`, `x86_64`, `arm` or `arm64`).
    ///
    /// # Examples
    ///
    /// ```rust
    /// let name = less_minecraft::Arch::X64.rule_name();
    /// assert_eq!(name, "x86_64");
    /// ```
    pub const fn rule_name(self) -> &'static str {
        match self {
            Arch::X86 => "x86",
            Arch::X64 => "x86_64",
            Arch::Arm32 => "arm",
            Arch::Arm64 => "arm64",
        }
    }

    /// Bits used inside native classifier templates such as `natives-windows-${arch}`.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// `"32"` for 32-bit architectures and `"64"` for 64-bit architectures.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let bits = less_minecraft::Arch::Arm64.bits();
    /// assert_eq!(bits, "64");
    /// ```
    pub const fn bits(self) -> &'static str {
        match self {
            Arch::X86 | Arch::Arm32 => "32",
            Arch::X64 | Arch::Arm64 => "64",
        }
    }

    /// Detects the architecture this crate was compiled for.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The [`Arch`] matching the compile target, defaulting to x86_64 for unknown values.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let arch = less_minecraft::Arch::current();
    /// ```
    pub fn current() -> Arch {
        match std::env::consts::ARCH {
            "x86" => Arch::X86,
            "arm" => Arch::Arm32,
            "aarch64" => Arch::Arm64,
            _ => Arch::X64,
        }
    }
}

impl Default for Platform {
    /// Returns the current platform as the default value.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The same value as [`Platform::current`].
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let platform = less_minecraft::Platform::default();
    /// ```
    fn default() -> Self {
        Self::current()
    }
}

impl Platform {
    /// Platform matching the machine this code runs on, including the detected OS version when
    /// available and no launch features enabled.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`Platform`] describing the current OS, architecture, optional OS version and an empty
    /// feature map.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let platform = less_minecraft::Platform::current();
    /// ```
    pub fn current() -> Self {
        Platform {
            os: Os::current(),
            arch: Arch::current(),
            os_version: version::detect_os_version(),
            features: HashMap::new(),
        }
    }

    /// Builds a platform with the given OS and architecture and no features.
    ///
    /// # Arguments
    ///
    /// * `os` - Operating system to use for rule evaluation.
    /// * `arch` - CPU architecture to use for rule evaluation.
    ///
    /// # Returns
    ///
    /// A [`Platform`] with the supplied OS and architecture, no OS version and no features.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let platform = less_minecraft::Platform::new(
    ///     less_minecraft::Os::Linux,
    ///     less_minecraft::Arch::Arm64,
    /// );
    /// ```
    pub fn new(os: Os, arch: Arch) -> Self {
        Platform {
            os,
            arch,
            os_version: None,
            features: HashMap::new(),
        }
    }

    /// Shorthand for Windows x86_64.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`Platform`] for Windows on x86_64.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let platform = less_minecraft::Platform::windows();
    /// ```
    pub fn windows() -> Self {
        Self::new(Os::Windows, Arch::X64)
    }

    /// Shorthand for macOS x86_64.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`Platform`] for macOS on x86_64.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let platform = less_minecraft::Platform::macos();
    /// ```
    pub fn macos() -> Self {
        Self::new(Os::MacOs, Arch::X64)
    }

    /// Shorthand for Linux x86_64.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A [`Platform`] for Linux on x86_64.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let platform = less_minecraft::Platform::linux();
    /// ```
    pub fn linux() -> Self {
        Self::new(Os::Linux, Arch::X64)
    }

    /// Sets the OS version string used by `rules.os.version`.
    ///
    /// # Arguments
    ///
    /// * `version` - OS version string, such as `"10.15.7"`, converted into a `String`.
    ///
    /// # Returns
    ///
    /// The updated [`Platform`] with `os_version` set to the supplied string.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let platform = less_minecraft::Platform::linux().with_version("6.1");
    /// ```
    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.os_version = Some(version.into());
        self
    }

    /// Enables or disables a Mojang feature flag.
    ///
    /// # Arguments
    ///
    /// * `name` - Feature flag name, such as `has_custom_resolution`.
    /// * `enabled` - Whether the feature should be treated as enabled.
    ///
    /// # Returns
    ///
    /// The updated [`Platform`] with the feature flag recorded.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let platform = less_minecraft::Platform::linux().with_feature("has_custom_resolution", true);
    /// ```
    pub fn with_feature(mut self, name: impl Into<String>, enabled: bool) -> Self {
        self.features.insert(name.into(), enabled);
        self
    }

    /// Returns whether a feature flag is enabled (missing flags are `false`).
    ///
    /// # Arguments
    ///
    /// * `name` - Feature flag name to look up.
    ///
    /// # Returns
    ///
    /// `true` when the flag is explicitly enabled, otherwise `false`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let platform = less_minecraft::Platform::linux().with_feature("is_demo_user", false);
    /// assert!(!platform.feature("is_demo_user"));
    /// ```
    pub fn feature(&self, name: &str) -> bool {
        self.features.get(name).copied().unwrap_or(false)
    }
}
