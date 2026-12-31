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
    ///
    /// # Arguments
    ///
    /// * `instance` - Instance configuration to launch.
    /// * `auth` - Authentication details used for the session.
    ///
    /// # Returns
    ///
    /// A newly constructed `LaunchRequest` with default endpoints and no optional overrides.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let request = LaunchRequest::new(instance, LaunchAuth::Offline { name: "Player".into() });
    /// ```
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

    /// Overrides the shared AppData root used during this launch.
    ///
    /// # Arguments
    ///
    /// * `root` - Path-like value convertible into the AppData root directory.
    ///
    /// # Returns
    ///
    /// The updated request with `data_root` set.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let request = request.with_data_root("/tmp/less-data");
    /// ```
    pub fn with_data_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.data_root = Some(root.into());
        self
    }

    /// Sets an explicit Java executable path for this launch.
    ///
    /// # Arguments
    ///
    /// * `path` - Path-like value convertible into the Java executable path.
    ///
    /// # Returns
    ///
    /// The updated request with `java_path` set.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let request = request.with_java_path("/usr/bin/java");
    /// ```
    pub fn with_java_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.java_path = Some(path.into());
        self
    }

    /// Replaces the launch endpoints used for downloads and API requests.
    ///
    /// # Arguments
    ///
    /// * `endpoints` - Endpoint configuration for this launch.
    ///
    /// # Returns
    ///
    /// The updated request with the new endpoints.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let request = request.with_endpoints(LaunchEndpoints::default());
    /// ```
    pub fn with_endpoints(mut self, endpoints: LaunchEndpoints) -> Self {
        self.endpoints = endpoints;
        self
    }

    /// Replaces the Microsoft authentication configuration.
    ///
    /// # Arguments
    ///
    /// * `config` - Microsoft OAuth configuration to use.
    ///
    /// # Returns
    ///
    /// The updated request with the new Microsoft configuration.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let request = request.with_microsoft_config(config);
    /// ```
    pub fn with_microsoft_config(mut self, config: MicrosoftAuthConfig) -> Self {
        self.microsoft = config;
        self
    }

    /// Sets the target platform used for rule evaluation.
    ///
    /// # Arguments
    ///
    /// * `platform` - Platform whose rules and feature flags should be applied.
    ///
    /// # Returns
    ///
    /// The updated request with `platform` set.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let request = request.with_platform(Platform::current());
    /// ```
    pub fn with_platform(mut self, platform: Platform) -> Self {
        self.platform = Some(platform);
        self
    }

    /// Sets the desired window resolution.
    ///
    /// # Arguments
    ///
    /// * `width` - Window width in pixels.
    /// * `height` - Window height in pixels.
    ///
    /// # Returns
    ///
    /// The updated request with `resolution` set.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let request = request.with_resolution(1280, 720);
    /// ```
    pub fn with_resolution(mut self, width: u32, height: u32) -> Self {
        self.resolution = Some((width, height));
        self
    }

    /// Replaces the extra JVM arguments passed to the game process.
    ///
    /// # Arguments
    ///
    /// * `args` - Iterable of string-like JVM argument values.
    ///
    /// # Returns
    ///
    /// The updated request with `jvm_args` replaced.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let request = request.with_jvm_args(["-XX:+UseG1GC"]);
    /// ```
    pub fn with_jvm_args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.jvm_args = args.into_iter().map(Into::into).collect();
        self
    }

    /// Replaces the extra game arguments appended after standard arguments.
    ///
    /// # Arguments
    ///
    /// * `args` - Iterable of string-like game argument values.
    ///
    /// # Returns
    ///
    /// The updated request with `extra_game_args` replaced.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let request = request.with_game_args(["--fullscreen"]);
    /// ```
    pub fn with_game_args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.extra_game_args = args.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the JVM heap size in megabytes.
    ///
    /// # Arguments
    ///
    /// * `ram_mb` - Amount of RAM in megabytes to allocate to the JVM.
    ///
    /// # Returns
    ///
    /// The updated request with `ram_mb` set.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let request = request.with_ram_mb(4096);
    /// ```
    pub fn with_ram_mb(mut self, ram_mb: u32) -> Self {
        self.ram_mb = ram_mb;
        self
    }

    /// Enables or disables re-hashing cached files on every launch (default: disabled).
    ///
    /// # Arguments
    ///
    /// * `verify` - Whether to verify cached files instead of trusting them.
    ///
    /// # Returns
    ///
    /// The updated request with `verify_every_launch` set.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let request = request.with_verify_every_launch(true);
    /// ```
    pub fn with_verify_every_launch(mut self, verify: bool) -> Self {
        self.verify_every_launch = verify;
        self
    }

    /// Feature flags map for the target platform (empty unless customized).
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A map of feature names to their enabled state, or an empty map when no platform is set.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let features = request.feature_map();
    /// ```
    pub fn feature_map(&self) -> HashMap<String, bool> {
        self.platform
            .as_ref()
            .map(|platform| platform.features.clone())
            .unwrap_or_default()
    }

    /// Human-readable loader name for logs.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The loader configured on the request's instance.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let loader = request.loader();
    /// ```
    pub fn loader(&self) -> Loader {
        self.instance.loader
    }
}
