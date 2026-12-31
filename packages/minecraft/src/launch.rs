//! Launch command builder: resolves classpath, JVM/game arguments and `${...}` placeholders.

use std::collections::HashMap;
use std::path::PathBuf;

use less_error::{Error, Result};
use crate::rules::allows;
use crate::types::{Argument, Os, Platform, ResolvedVersion};

pub use crate::types::{AuthInfo, LaunchCommand, LaunchOptions, LaunchPaths};

impl AuthInfo {
    /// Builds an offline-mode auth block with token `0` and `user_type = "legacy"`.
    ///
    /// # Arguments
    ///
    /// * `username` - Player name to display and pass as `${auth_player_name}`.
    /// * `uuid` - Offline player UUID string passed as `${auth_uuid}`.
    ///
    /// # Returns
    ///
    /// An [`AuthInfo`] with the legacy user type, a zero access token, and empty client id/xuid.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let auth = AuthInfo::offline("Steve", "uuid-steve");
    /// ```
    pub fn offline(username: impl Into<String>, uuid: impl Into<String>) -> Self {
        AuthInfo {
            username: username.into(),
            uuid: uuid.into(),
            access_token: "0".to_string(),
            user_type: "legacy".to_string(),
            client_id: String::new(),
            xuid: String::new(),
        }
    }

    /// Builds a Microsoft auth block with `user_type = "msa"`.
    ///
    /// # Arguments
    ///
    /// * `username` - Microsoft account player name passed as `${auth_player_name}`.
    /// * `uuid` - Account UUID string passed as `${auth_uuid}`.
    /// * `access_token` - Microsoft access token used for authentication placeholders.
    ///
    /// # Returns
    ///
    /// An [`AuthInfo`] with the `msa` user type and empty client id/xuid.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let auth = AuthInfo::microsoft("Steve", "uuid-steve", "token-value");
    /// ```
    pub fn microsoft(
        username: impl Into<String>,
        uuid: impl Into<String>,
        access_token: impl Into<String>,
    ) -> Self {
        AuthInfo {
            username: username.into(),
            uuid: uuid.into(),
            access_token: access_token.into(),
            user_type: "msa".to_string(),
            client_id: String::new(),
            xuid: String::new(),
        }
    }
}

impl LaunchPaths {
    /// Creates paths with `<root>/natives` as the default natives directory.
    ///
    /// # Arguments
    ///
    /// * `java` - Path to the Java executable used to launch the game.
    /// * `root` - Version root directory containing `libraries/`, `assets/` and natives.
    /// * `game_dir` - Working directory passed to Minecraft as the game directory.
    ///
    /// # Returns
    ///
    /// A [`LaunchPaths`] with the natives directory derived as `<root>/natives`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let paths = LaunchPaths::new("java", "/root", "/root/game");
    /// ```
    pub fn new(java: impl Into<PathBuf>, root: impl Into<PathBuf>, game_dir: impl Into<PathBuf>) -> Self {
        let root = root.into();
        LaunchPaths {
            java: java.into(),
            natives_dir: root.join("natives"),
            root,
            game_dir: game_dir.into(),
        }
    }

    /// Overrides the natives extraction directory.
    ///
    /// # Arguments
    ///
    /// * `natives_dir` - Directory where native libraries are extracted and loaded from.
    ///
    /// # Returns
    ///
    /// The updated [`LaunchPaths`] with `natives_dir` replaced.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let paths = LaunchPaths::new("java", "/root", "/root/game").with_natives_dir("/root/natives");
    /// ```
    pub fn with_natives_dir(mut self, natives_dir: impl Into<PathBuf>) -> Self {
        self.natives_dir = natives_dir.into();
        self
    }

    /// `<root>/libraries`.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The `<root>/libraries` directory path for Maven library downloads.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let libs = paths.libraries_dir();
    /// ```
    pub fn libraries_dir(&self) -> PathBuf {
        self.root.join("libraries")
    }

    /// `<root>/assets`.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The `<root>/assets` directory path for game assets and log configs.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let assets = paths.assets_dir();
    /// ```
    pub fn assets_dir(&self) -> PathBuf {
        self.root.join("assets")
    }
}

impl LaunchOptions {
    /// Creates default options (`release`, current platform, no extra args) for a version.
    ///
    /// # Arguments
    ///
    /// * `version_name` - Version name exposed as `${version_name}`.
    /// * `paths` - Java, root, game directory and natives paths for the launch.
    ///
    /// # Returns
    ///
    /// A [`LaunchOptions`] with release type, default auth, current platform, and no RAM/resolution
    /// or extra arguments/classpath configured.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let options = LaunchOptions::new("1.21.4", paths);
    /// ```
    pub fn new(version_name: impl Into<String>, paths: LaunchPaths) -> Self {
        LaunchOptions {
            version_name: version_name.into(),
            version_type: "release".to_string(),
            paths,
            auth: AuthInfo::default(),
            platform: Platform::current(),
            ram_mb: None,
            resolution: None,
            extra_jvm_args: Vec::new(),
            extra_game_args: Vec::new(),
            extra_classpath: Vec::new(),
        }
    }

    /// Replaces the default (empty) auth information.
    ///
    /// # Arguments
    ///
    /// * `auth` - Authentication block containing username, UUID, token, and user type.
    ///
    /// # Returns
    ///
    /// The updated [`LaunchOptions`] with `auth` stored.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let options = LaunchOptions::new("1.21.4", paths).with_auth(AuthInfo::offline("Steve", "uuid-steve"));
    /// ```
    pub fn with_auth(mut self, auth: AuthInfo) -> Self {
        self.auth = auth;
        self
    }

    /// Sets the target platform for rule and feature evaluation.
    ///
    /// # Arguments
    ///
    /// * `platform` - Operating system and feature flags evaluated against argument rules.
    ///
    /// # Returns
    ///
    /// The updated [`LaunchOptions`] with `platform` stored.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let options = LaunchOptions::new("1.21.4", paths).with_platform(Platform::macos());
    /// ```
    pub fn with_platform(mut self, platform: Platform) -> Self {
        self.platform = platform;
        self
    }

    /// Sets `-Xmx{ram_mb}M` for the JVM.
    ///
    /// # Arguments
    ///
    /// * `ram_mb` - Maximum JVM heap size in megabytes.
    ///
    /// # Returns
    ///
    /// The updated [`LaunchOptions`] with the RAM limit stored.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let options = LaunchOptions::new("1.21.4", paths).with_ram_mb(4096);
    /// ```
    pub fn with_ram_mb(mut self, ram_mb: u32) -> Self {
        self.ram_mb = Some(ram_mb);
        self
    }

    /// Enables custom resolution (`${resolution_width}` / `${resolution_height}` substitution).
    ///
    /// # Arguments
    ///
    /// * `width` - Window width in pixels passed as `${resolution_width}`.
    /// * `height` - Window height in pixels passed as `${resolution_height}`.
    ///
    /// # Returns
    ///
    /// The updated [`LaunchOptions`] with the resolution stored and `has_custom_resolution` enabled.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let options = LaunchOptions::new("1.21.4", paths).with_resolution(1280, 720);
    /// ```
    pub fn with_resolution(mut self, width: u32, height: u32) -> Self {
        self.resolution = Some((width, height));
        self
    }
}

impl LaunchCommand {
    /// Full argv including the java executable, ready for `Command::new(&argv[0]).args(&argv[1..])`.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A vector containing the Java path, JVM arguments, main class, and game arguments in order.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let argv = command.argv();
    /// ```
    pub fn argv(&self) -> Vec<String> {
        let mut argv = Vec::new();
        argv.push(self.java.to_string_lossy().to_string());
        argv.extend(self.jvm_args.iter().cloned());
        argv.push(self.main_class.clone());
        argv.extend(self.game_args.iter().cloned());
        argv
    }
}

/// Builds a ready-to-spawn launch command from a resolved version and launch options.
///
/// Supports modern `arguments.game` / `arguments.jvm` and legacy `minecraftArguments`. Conditional
/// arguments are filtered by rules against `options.platform` (with `has_custom_resolution`
/// enabled when `resolution` is set). All `${...}` placeholders documented on [`LaunchOptions`]
/// are substituted. Extra classpath entries are appended after the version's libraries and client
/// jar. For versions without JVM arguments, `-Djava.library.path=... -cp <classpath>` is added
/// automatically.
///
/// Returns [`Error::MissingField`] when the resolved version has no `main_class`.
///
/// # Arguments
///
/// * `resolved` - Resolved version details with libraries, client jar, arguments, and main class.
/// * `options` - Launch options providing paths, auth, platform, version name, and extra arguments.
///
/// # Returns
///
/// A [`LaunchCommand`] containing the Java path, JVM args, main class, game args, and classpath.
///
/// # Examples
///
/// ```rust,ignore
/// let command = build_launch_command(&resolved, &options)?;
/// ```
pub fn build_launch_command(
    resolved: &ResolvedVersion,
    options: &LaunchOptions,
) -> Result<LaunchCommand> {
    if resolved.main_class.is_empty() {
        return Err(Error::MissingField("mainClass".to_string()));
    }

    let mut platform = options.platform.clone();
    if options.resolution.is_some() {
        platform
            .features
            .insert("has_custom_resolution".to_string(), true);
    }

    let libraries_dir = options.paths.libraries_dir();
    let assets_dir = options.paths.assets_dir();

    let mut classpath: Vec<PathBuf> = Vec::new();
    for lib in resolved.artifact_libraries() {
        classpath.push(options.paths.root.join(&lib.relative_path));
    }
    if let Some(client) = &resolved.client {
        classpath.push(options.paths.root.join(&client.path));
    }
    classpath.extend(options.extra_classpath.iter().cloned());
    let separator = if platform.os == Os::Windows { ";" } else { ":" };
    let classpath_string = classpath
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join(separator);

    let version_name = if options.version_name.is_empty() {
        resolved.id.clone()
    } else {
        options.version_name.clone()
    };
    let mut vars = HashMap::new();
    vars.insert("auth_player_name", options.auth.username.clone());
    vars.insert("auth_uuid", options.auth.uuid.clone());
    vars.insert("auth_access_token", options.auth.access_token.clone());
    vars.insert("clientid", options.auth.client_id.clone());
    vars.insert("auth_xuid", options.auth.xuid.clone());
    vars.insert(
        "auth_session",
        format!("token:{}:{}", options.auth.access_token, options.auth.uuid),
    );
    vars.insert(
        "user_type",
        if options.auth.user_type.is_empty() {
            "legacy".to_string()
        } else {
            options.auth.user_type.clone()
        },
    );
    vars.insert("version_name", version_name);
    vars.insert("version_type", options.version_type.clone());
    vars.insert("game_directory", options.paths.game_dir.to_string_lossy().to_string());
    vars.insert("assets_root", assets_dir.to_string_lossy().to_string());
    vars.insert("assets_index_name", resolved.asset_index_id().to_string());
    vars.insert("natives_directory", options.paths.natives_dir.to_string_lossy().to_string());
    vars.insert("library_directory", libraries_dir.to_string_lossy().to_string());
    vars.insert("classpath", classpath_string);
    vars.insert("classpath_separator", separator.to_string());
    vars.insert("launcher_name", "less-launcher".to_string());
    vars.insert("launcher_version", less_version::version().to_string());
    vars.insert("user_properties", "{}".to_string());
    vars.insert("game_assets", assets_dir.to_string_lossy().to_string());
    if let Some(log) = &resolved.log_config {
        vars.insert(
            "path",
            options
                .paths
                .root
                .join("assets")
                .join("log_configs")
                .join(&log.id)
                .to_string_lossy()
                .to_string(),
        );
    }
    if let Some((width, height)) = options.resolution {
        vars.insert("resolution_width", width.to_string());
        vars.insert("resolution_height", height.to_string());
    }

    let mut jvm_args = Vec::new();
    let mut game_args = Vec::new();

    if let Some(arguments) = &resolved.arguments {
        collect_arguments(&arguments.jvm, &platform, &vars, &mut jvm_args);
        collect_arguments(&arguments.game, &platform, &vars, &mut game_args);
    }
    if let Some(template) = &resolved.minecraft_arguments
        && resolved.arguments.is_none()
    {
        for arg in template.split_whitespace() {
            game_args.push(expand(arg, &vars));
        }
    }

    // Legacy versions have no `arguments.jvm`, so add the classpath/native JVM args before
    // appending the logging argument. Otherwise the logging arg alone would make `jvm_args`
    // non-empty and the classpath would be missing.
    if jvm_args.is_empty() {
        jvm_args.push(format!(
            "-Djava.library.path={}",
            options.paths.natives_dir.to_string_lossy()
        ));
        jvm_args.push("-cp".to_string());
        jvm_args.push(expand("${classpath}", &vars));
    }
    if let Some(argument) = &resolved.log_argument {
        jvm_args.push(expand(argument, &vars));
    }
    if let Some(ram_mb) = options.ram_mb {
        jvm_args.insert(0, format!("-Xmx{ram_mb}M"));
    }
    jvm_args.extend(options.extra_jvm_args.iter().cloned());
    game_args.extend(options.extra_game_args.iter().cloned());

    Ok(LaunchCommand {
        java: options.paths.java.clone(),
        jvm_args,
        main_class: resolved.main_class.clone(),
        game_args,
        classpath,
    })
}

/// Expands plain arguments and rule-allowed conditional arguments into an output list.
///
/// # Arguments
///
/// * `arguments` - Argument entries from `arguments.jvm` or `arguments.game`.
/// * `platform` - Platform and feature flags used to evaluate conditional argument rules.
/// * `vars` - Placeholder variable map used to expand `${...}` references in argument values.
/// * `out` - Output vector that expanded argument strings are appended to.
///
/// # Returns
///
/// Nothing is returned; expanded argument strings are appended to `out` in order.
///
/// # Examples
///
/// ```rust,ignore
/// collect_arguments(&arguments.jvm, &platform, &vars, &mut jvm_args);
/// ```
fn collect_arguments(
    arguments: &[Argument],
    platform: &Platform,
    vars: &HashMap<&str, String>,
    out: &mut Vec<String>,
) {
    for argument in arguments {
        match argument {
            Argument::Plain(value) => out.push(expand(value, vars)),
            Argument::Conditional(conditional) => {
                if allows(Some(&conditional.rules), platform) {
                    for value in conditional.value.iter() {
                        out.push(expand(value, vars));
                    }
                }
            }
        }
    }
}

/// Replaces every `${name}` placeholder in a string using the provided variable map.
///
/// # Arguments
///
/// * `value` - Raw argument template that may contain `${name}` placeholders.
/// * `vars` - Map of placeholder names to replacement strings.
///
/// # Returns
///
/// A new string with all matching placeholders substituted.
///
/// # Examples
///
/// ```rust,ignore
/// let expanded = expand("${game_directory}", &vars);
/// ```
fn expand(value: &str, vars: &HashMap<&str, String>) -> String {
    let mut out = value.to_string();
    for (name, replacement) in vars {
        out = out.replace(&format!("${{{name}}}"), replacement);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::*;

    fn resolved_with_args() -> ResolvedVersion {
        let details: VersionDetails = serde_json::from_value(serde_json::json!({
            "id": "1.21.4",
            "type": "release",
            "mainClass": "net.minecraft.client.main.Main",
            "assets": "19",
            "assetIndex": { "id": "19", "url": "https://example.invalid/19.json" },
            "downloads": {
                "client": { "url": "https://example.invalid/client.jar", "sha1": "c", "size": 1 }
            },
            "libraries": [
                { "name": "com.example:lib:1.0", "downloads": { "artifact": { "url": "https://example.invalid/lib.jar" } } }
            ],
            "arguments": {
                "jvm": [
                    "-Djava.library.path=${natives_directory}",
                    "-cp",
                    "${classpath}",
                    {
                        "rules": [{ "action": "allow", "os": { "name": "osx" } }],
                        "value": ["-XstartOnFirstThread"]
                    }
                ],
                "game": [
                    "--username", "${auth_player_name}",
                    "--version", "${version_name}",
                    "--gameDir", "${game_directory}",
                    "--assetsDir", "${assets_root}",
                    "--assetIndex", "${assets_index_name}",
                    "--uuid", "${auth_uuid}",
                    "--accessToken", "${auth_access_token}",
                    "--userType", "${user_type}",
                    "--versionType", "${version_type}",
                    {
                        "rules": [{ "action": "allow", "features": { "has_custom_resolution": true } }],
                        "value": ["--width", "${resolution_width}", "--height", "${resolution_height}"]
                    }
                ]
            }
        }))
        .unwrap();
        crate::resolve::resolve_version(&details, &Platform::windows()).unwrap()
    }

    fn paths() -> LaunchPaths {
        LaunchPaths::new("java", "/root", "/root/game").with_natives_dir("/root/natives")
    }

    #[test]
    fn builds_args_with_placeholder_substitution_and_rules() {
        let resolved = resolved_with_args();
        let options = LaunchOptions::new("1.21.4", paths())
            .with_auth(AuthInfo::offline("Steve", "uuid-steve"))
            .with_platform(Platform::windows())
            .with_ram_mb(4096)
            .with_resolution(1280, 720);

        let command = build_launch_command(&resolved, &options).unwrap();
        assert_eq!(command.main_class, "net.minecraft.client.main.Main");
        assert_eq!(command.jvm_args[0], "-Xmx4096M");
        assert!(command.jvm_args.contains(&"-Djava.library.path=/root/natives".to_string()));
        assert!(!command.jvm_args.contains(&"-XstartOnFirstThread".to_string()));
        let game = command.game_args.join(" ");
        assert!(game.contains("--username Steve"));
        assert!(game.contains("--gameDir /root/game"));
        assert!(game.contains("--assetIndex 19"));
        assert!(game.contains("--width 1280 --height 720"));
        assert!(game.contains("--userType legacy"));

        let argv = command.argv();
        assert_eq!(argv[0], "java");
        assert_eq!(command.classpath.len(), 2);
        assert!(command.jvm_args.contains(&command.classpath.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>().join(";")));
    }

    #[test]
    fn legacy_logging_config_still_gets_classpath_and_natives_args() {
        let details: VersionDetails = serde_json::from_value(serde_json::json!({
            "id": "1.8.6",
            "mainClass": "net.minecraft.client.main.Main",
            "minecraftArguments": "--username ${auth_player_name} --version ${version_name}",
            "downloads": {
                "client": { "url": "https://example.invalid/client.jar", "sha1": "c", "size": 1 }
            },
            "libraries": [
                { "name": "com.example:lib:1.0", "downloads": { "artifact": { "url": "https://example.invalid/lib.jar" } } }
            ],
            "logging": {
                "client": {
                    "argument": "-Dlog4j.configurationFile=${path}",
                    "file": {
                        "id": "client-1.7.xml",
                        "sha1": "abc",
                        "size": 10,
                        "url": "https://example.invalid/log.xml"
                    }
                }
            }
        }))
        .unwrap();
        let resolved = crate::resolve::resolve_version(&details, &Platform::windows()).unwrap();
        let options = LaunchOptions::new("1.8.6", paths())
            .with_auth(AuthInfo::offline("Steve", "uuid"))
            .with_platform(Platform::windows());
        let command = build_launch_command(&resolved, &options).unwrap();
        assert!(command.jvm_args.contains(&"-Djava.library.path=/root/natives".to_string()));
        assert!(command.jvm_args.contains(&"-cp".to_string()));
        assert!(
            command
                .jvm_args
                .iter()
                .any(|arg| arg.contains("lib-1.0.jar") && arg.contains("1.8.6.jar")),
            "classpath missing: {:?}",
            command.jvm_args
        );
        assert!(command
            .jvm_args
            .iter()
            .any(|arg| arg.starts_with("-Dlog4j.configurationFile=")));
        assert_eq!(command.main_class, "net.minecraft.client.main.Main");
    }

    #[test]
    fn macos_gets_conditional_jvm_arg() {
        let resolved = resolved_with_args();
        let options = LaunchOptions::new("1.21.4", paths()).with_platform(Platform::macos());
        let command = build_launch_command(&resolved, &options).unwrap();
        assert!(command.jvm_args.contains(&"-XstartOnFirstThread".to_string()));
        assert!(command.jvm_args.iter().any(|a| a.contains(':')));
        assert!(!command.game_args.iter().any(|a| a == "--width"));
    }

    #[test]
    fn legacy_minecraft_arguments_fallback() {
        let details: VersionDetails = serde_json::from_value(serde_json::json!({
            "id": "1.8.9",
            "mainClass": "net.minecraft.client.main.Main",
            "minecraftArguments": "--username ${auth_player_name} --version ${version_name}",
            "downloads": { "client": { "url": "https://example.invalid/c.jar" } }
        }))
        .unwrap();
        let resolved = crate::resolve::resolve_version(&details, &Platform::windows()).unwrap();
        let options = LaunchOptions::new("1.8.9", paths())
            .with_auth(AuthInfo::offline("Alex", "uuid-alex"))
            .with_platform(Platform::windows());
        let command = build_launch_command(&resolved, &options).unwrap();
        assert!(command.jvm_args.contains(&"-cp".to_string()));
        assert_eq!(command.game_args, vec!["--username", "Alex", "--version", "1.8.9"]);
    }

    #[test]
    fn logging_argument_and_auth_session_placeholders_expand() {
        let details: VersionDetails = serde_json::from_value(serde_json::json!({
            "id": "26.4.1",
            "mainClass": "net.minecraft.client.main.Main",
            "logging": {
                "client": {
                    "argument": "-Dlog4j.configurationFile=${path}",
                    "file": {
                        "id": "client-1.12.xml",
                        "sha1": "abc",
                        "size": 10,
                        "url": "https://example.invalid/log.xml"
                    },
                    "type": "log4j2-xml"
                }
            },
            "arguments": {
                "jvm": ["-cp", "${classpath}"],
                "game": ["--session", "${auth_session}"]
            }
        }))
        .unwrap();
        let resolved = crate::resolve::resolve_version(&details, &Platform::windows()).unwrap();
        assert!(resolved.log_config.is_some());
        assert_eq!(
            resolved.log_argument.as_deref(),
            Some("-Dlog4j.configurationFile=${path}")
        );
        let options = LaunchOptions::new("26.4.1", paths())
            .with_auth(AuthInfo::offline("Steve", "uuid-steve"))
            .with_platform(Platform::windows());
        let command = build_launch_command(&resolved, &options).unwrap();
        assert!(command.jvm_args.contains(
            &"-Dlog4j.configurationFile=/root/assets/log_configs/client-1.12.xml".to_string()
        ));
        assert!(command
            .game_args
            .contains(&"token:0:uuid-steve".to_string()));
    }

    #[test]
    fn missing_main_class_is_an_error() {
        let resolved = ResolvedVersion {
            id: "broken".into(),
            kind: String::new(),
            main_class: String::new(),
            java_major: 21,
            java_component: None,
            assets: "legacy".into(),
            asset_index: None,
            log_config: None,
            log_argument: None,
            client: None,
            libraries: Vec::new(),
            arguments: None,
            minecraft_arguments: None,
        };
        let options = LaunchOptions::new("broken", paths());
        assert!(matches!(
            build_launch_command(&resolved, &options),
            Err(Error::MissingField(_))
        ));
    }
}
