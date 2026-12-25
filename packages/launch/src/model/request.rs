use std::collections::HashMap;
use std::path::PathBuf;

use less_core::{Instance, Loader};
use less_minecraft::Platform;

use crate::model::{LaunchAuth, LaunchEndpoints, MicrosoftAuthConfig};

/// Complete launch request built by the UI or tests.
#[derive(Clone, Debug)]
pub struct LaunchRequest {
    pub instance: Instance,
    pub auth: LaunchAuth,
    /// Explicit Java executable from the active Java profile, if any.
    pub java_path: Option<PathBuf>,
    /// Override for the shared AppData root (tests/dev; `None` uses `app_data_dir()`).
    pub data_root: Option<PathBuf>,
    pub endpoints: LaunchEndpoints,
    pub microsoft: MicrosoftAuthConfig,
    /// Target platform used for rule evaluation (defaults to the current host).
    pub platform: Option<Platform>,
    pub resolution: Option<(u32, u32)>,
    pub jvm_args: Vec<String>,
    pub extra_game_args: Vec<String>,
    pub ram_mb: u32,
    /// Re-hash existing cached game/runtime files on every launch. Defaults to `false`.
    pub verify_every_launch: bool,
}

impl LaunchRequest {
    /// Creates a request for `instance` with secure defaults (offline auth, current platform).
    pub fn new(instance: Instance, auth: LaunchAuth) -> Self {
        let ram_mb = u32::from(instance.ram_gb.max(1)) * 1024;
        LaunchRequest {
            instance,
            auth,
            java_path: None,
            data_root: None,
            endpoints: LaunchEndpoints::default(),
            microsoft: MicrosoftAuthConfig::default(),
            platform: None,
            resolution: None,
            jvm_args: Vec::new(),
            extra_game_args: Vec::new(),
            ram_mb,
            verify_every_launch: false,
        }
    }

    pub fn with_data_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.data_root = Some(root.into());
        self
    }

    pub fn with_java_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.java_path = Some(path.into());
        self
    }

    pub fn with_endpoints(mut self, endpoints: LaunchEndpoints) -> Self {
        self.endpoints = endpoints;
        self
    }

    pub fn with_microsoft_config(mut self, config: MicrosoftAuthConfig) -> Self {
        self.microsoft = config;
        self
    }

    pub fn with_platform(mut self, platform: Platform) -> Self {
        self.platform = Some(platform);
        self
    }

    pub fn with_resolution(mut self, width: u32, height: u32) -> Self {
        self.resolution = Some((width, height));
        self
    }

    pub fn with_jvm_args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.jvm_args = args.into_iter().map(Into::into).collect();
        self
    }

    pub fn with_game_args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.extra_game_args = args.into_iter().map(Into::into).collect();
        self
    }

    pub fn with_ram_mb(mut self, ram_mb: u32) -> Self {
        self.ram_mb = ram_mb;
        self
    }

    /// Enables or disables re-hashing cached files on every launch (default: disabled).
    pub fn with_verify_every_launch(mut self, verify: bool) -> Self {
        self.verify_every_launch = verify;
        self
    }

    /// Feature flags map for the target platform (empty unless customized).
    pub fn feature_map(&self) -> HashMap<String, bool> {
        self.platform
            .as_ref()
            .map(|platform| platform.features.clone())
            .unwrap_or_default()
    }

    /// Human-readable loader name for logs.
    pub fn loader(&self) -> Loader {
        self.instance.loader
    }
}
