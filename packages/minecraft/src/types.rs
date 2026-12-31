//! Data types and DTOs used across the crate. Behaviour lives in the domain modules.

use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Mojang JSON models
// ---------------------------------------------------------------------------

/// Root document returned by Mojang's `version_manifest_v2.json`.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct VersionManifest {
    /// Latest release and snapshot version ids.
    pub latest: LatestVersions,
    /// Every version published by Mojang, newest first.
    #[serde(default)]
    pub versions: Vec<VersionEntry>,
}

/// Latest version ids advertised by the manifest.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct LatestVersions {
    /// Latest stable release id (e.g. `1.21.4`).
    pub release: String,
    /// Latest snapshot id (e.g. `25w02a`).
    pub snapshot: String,
}

/// One entry in the version manifest list.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct VersionEntry {
    /// Version id used by Mojang (e.g. `1.21.4`).
    pub id: String,
    /// Version kind (`release`, `snapshot`, `old_beta`, ...).
    #[serde(rename = "type")]
    pub kind: String,
    /// URL of this version's detail JSON.
    pub url: String,
    /// Last update timestamp (ISO-8601) if provided.
    #[serde(default)]
    pub time: Option<String>,
    /// Release timestamp (ISO-8601) if provided.
    #[serde(rename = "releaseTime", default)]
    pub release_time: Option<String>,
    /// SHA1 checksum of the version JSON, if provided.
    #[serde(default)]
    pub sha1: Option<String>,
    /// Mojang compliance level (1 for modern versions).
    #[serde(rename = "complianceLevel", default)]
    pub compliance_level: Option<u32>,
}

/// Parsed version detail JSON (`versions/<id>/<id>.json` on Mojang's servers).
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct VersionDetails {
    /// Version id.
    #[serde(default)]
    pub id: String,
    /// Version kind (`release`, `snapshot`, ...).
    #[serde(rename = "type", default)]
    pub kind: String,
    /// Last update timestamp.
    #[serde(default)]
    pub time: Option<String>,
    /// Release timestamp.
    #[serde(rename = "releaseTime", default)]
    pub release_time: Option<String>,
    /// Main Java class to launch (e.g. `net.minecraft.client.main.Main`).
    #[serde(rename = "mainClass", default)]
    pub main_class: String,
    /// Parent version id this JSON inherits from, if any.
    #[serde(rename = "inheritsFrom", default)]
    pub inherits_from: Option<String>,
    /// Asset index name (`legacy`, `pre-1.6`, or a numeric id).
    #[serde(default)]
    pub assets: Option<String>,
    /// Asset index metadata including its download URL.
    #[serde(rename = "assetIndex", default)]
    pub asset_index: Option<AssetIndexRef>,
    /// Client/server jar downloads.
    #[serde(default)]
    pub downloads: VersionDownloads,
    /// Logging configuration (log4j config file) to download and pass to the game.
    #[serde(default)]
    pub logging: Option<LoggingConfig>,
    /// Required Java runtime metadata.
    #[serde(rename = "javaVersion", default)]
    pub java_version: Option<JavaVersion>,
    /// Libraries required to run the version.
    #[serde(default)]
    pub libraries: Vec<Library>,
    /// Modern (1.13+) argument template split into `game` and `jvm`.
    #[serde(default)]
    pub arguments: Option<Arguments>,
    /// Pre-1.13 argument template (`--username ${auth_player_name} ...`).
    #[serde(rename = "minecraftArguments", default)]
    pub minecraft_arguments: Option<String>,
    /// Minimum launcher version required by Mojang.
    #[serde(rename = "minimumLauncherVersion", default)]
    pub minimum_launcher_version: Option<u32>,
    /// Mojang compliance level.
    #[serde(rename = "complianceLevel", default)]
    pub compliance_level: Option<u32>,
    /// Version id of the jar that holds the client download when inherited from a parent.
    #[serde(skip)]
    pub client_jar_id: Option<String>,
}

/// Downloadable files listed under `downloads` in a version JSON.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct VersionDownloads {
    /// Client jar.
    #[serde(default)]
    pub client: Option<DownloadInfo>,
    /// Client mappings (ProGuard/Mojang mappings).
    #[serde(rename = "client_mappings", default)]
    pub client_mappings: Option<DownloadInfo>,
    /// Server jar.
    #[serde(default)]
    pub server: Option<DownloadInfo>,
    /// Server mappings.
    #[serde(rename = "server_mappings", default)]
    pub server_mappings: Option<DownloadInfo>,
}

/// URL + checksum + size of a downloadable file.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct DownloadInfo {
    /// SHA1 hex digest if provided by Mojang.
    #[serde(default)]
    pub sha1: Option<String>,
    /// File size in bytes if provided.
    #[serde(default)]
    pub size: Option<u64>,
    /// Download URL.
    #[serde(default)]
    pub url: String,
}

/// Reference to the asset index JSON (`assetIndex` in version JSON).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct AssetIndexRef {
    /// Asset index id (e.g. `19`).
    pub id: String,
    /// SHA1 of the index JSON, if provided.
    #[serde(default)]
    pub sha1: Option<String>,
    /// Size of the index JSON in bytes, if provided.
    #[serde(default)]
    pub size: Option<u64>,
    /// Total size of all assets in the index, if provided.
    #[serde(rename = "totalSize", default)]
    pub total_size: Option<u64>,
    /// URL to download the asset index JSON.
    pub url: String,
}

/// Logging configuration block in a version JSON (`logging`).
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct LoggingConfig {
    /// Client-side logging configuration.
    #[serde(default)]
    pub client: Option<LoggingClient>,
}

/// Client logging entry (`logging.client`).
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct LoggingClient {
    /// JVM argument template such as `-Dlog4j.configurationFile=${path}`.
    #[serde(default)]
    pub argument: Option<String>,
    /// Downloadable log configuration file.
    #[serde(default)]
    pub file: Option<LogFile>,
    /// Logging backend type (`log4j2-xml`, ...).
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
}

/// Download metadata for a log configuration file (`logging.client.file`).
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct LogFile {
    /// File id, also used as the file name under `assets/log_configs/`.
    pub id: String,
    /// SHA1 checksum, if provided.
    #[serde(default)]
    pub sha1: Option<String>,
    /// File size in bytes, if provided.
    #[serde(default)]
    pub size: Option<u64>,
    /// Download URL.
    #[serde(default)]
    pub url: String,
}

/// Java runtime requirement of a version.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct JavaVersion {
    /// Mojang runtime component name (e.g. `java-runtime-delta`).
    #[serde(default)]
    pub component: String,
    /// Required Java major version (e.g. `21`).
    #[serde(rename = "majorVersion", default)]
    pub major_version: u32,
}

/// One entry in `libraries`.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct Library {
    /// Maven coordinate, e.g. `org.lwjgl:lwjgl:3.3.3`.
    pub name: String,
    /// Maven repository base URL, used when `downloads.artifact.url` is missing.
    #[serde(default)]
    pub url: Option<String>,
    /// Optional top-level SHA1 used by loader profiles such as Fabric.
    #[serde(default)]
    pub sha1: Option<String>,
    /// Optional top-level file size used by loader profiles such as Fabric.
    #[serde(default)]
    pub size: Option<u64>,
    /// Explicit artifact and classifier downloads.
    #[serde(default)]
    pub downloads: LibraryDownloads,
    /// Map of OS rule name (`windows`, `osx`, `linux`) to native classifier.
    #[serde(default)]
    pub natives: HashMap<String, String>,
    /// Rules controlling which files to exclude when extracting natives.
    #[serde(default)]
    pub extract: ExtractRules,
    /// OS/feature rules deciding whether the library applies.
    #[serde(default)]
    pub rules: Option<Vec<Rule>>,
}

/// Artifact and classifier downloads of a library.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct LibraryDownloads {
    /// Main jar (added to the Java classpath).
    #[serde(default)]
    pub artifact: Option<DownloadInfo>,
    /// Extra jars keyed by classifier (e.g. `natives-windows`).
    #[serde(default)]
    pub classifiers: HashMap<String, DownloadInfo>,
}

/// Native extraction rules (`extract.exclude`).
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct ExtractRules {
    /// Path prefixes excluded when extracting a native jar.
    #[serde(default)]
    pub exclude: Vec<String>,
}

/// Action taken when a [`Rule`] matches.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RuleAction {
    /// Allow the library/argument.
    Allow,
    /// Disallow the library/argument.
    Disallow,
}

/// Conditional rule from a version JSON.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Rule {
    /// What happens when this rule matches.
    pub action: RuleAction,
    /// OS constraint (name, arch, version pattern).
    #[serde(default)]
    pub os: Option<OsRule>,
    /// Feature constraints (e.g. `has_custom_resolution`).
    #[serde(default)]
    pub features: Option<HashMap<String, bool>>,
}

/// Operating system constraint of a [`Rule`].
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct OsRule {
    /// OS name (`windows`, `osx`, `linux`).
    #[serde(default)]
    pub name: Option<String>,
    /// OS version pattern (simple regex such as `^10\\.`).
    #[serde(default)]
    pub version: Option<String>,
    /// CPU architecture (`x86`, `x86_64`, `arm64`, ...).
    #[serde(default)]
    pub arch: Option<String>,
}

/// Modern launch argument container.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct Arguments {
    /// Arguments passed to the game after the main class.
    #[serde(default)]
    pub game: Vec<Argument>,
    /// Arguments passed to the JVM before the main class.
    #[serde(default)]
    pub jvm: Vec<Argument>,
}

/// A plain string argument or a conditional argument object.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum Argument {
    /// Always-included argument string (may contain `${placeholder}` tokens).
    Plain(String),
    /// Argument guarded by rules.
    Conditional(ConditionalArgument),
}

/// Argument entry with `rules` and one or more `value`s.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ConditionalArgument {
    /// Rules that must allow this argument.
    #[serde(default)]
    pub rules: Vec<Rule>,
    /// Single or multiple argument strings.
    pub value: ArgumentValue,
}

/// Value of a [`ConditionalArgument`] (`string` or `string[]` in JSON).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum ArgumentValue {
    /// Single argument string.
    One(String),
    /// List of argument strings.
    Many(Vec<String>),
}

impl ArgumentValue {
    /// Iterates over argument strings regardless of whether the value is one or many.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// An iterator yielding each argument string as a `&str`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// let value = less_minecraft::ArgumentValue::Many(vec!["--demo".into(), "--windowed".into()]);
    /// let args: Vec<&str> = value.iter().collect();
    /// assert_eq!(args, vec!["--demo", "--windowed"]);
    /// ```
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        match self {
            ArgumentValue::One(value) => std::slice::from_ref(value).iter().map(String::as_str),
            ArgumentValue::Many(values) => values.iter().map(String::as_str),
        }
    }
}

/// Asset index JSON (`assets/indexes/<id>.json`).
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct AssetIndex {
    /// Logical asset path mapped to its hashed object.
    #[serde(default)]
    pub objects: HashMap<String, AssetObject>,
}

/// Hashed object entry inside an [`AssetIndex`].
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct AssetObject {
    /// SHA1 hash (also the object file name).
    pub hash: String,
    /// Object size in bytes.
    #[serde(default)]
    pub size: u64,
}

// ---------------------------------------------------------------------------
// Platform
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// Resolution
// ---------------------------------------------------------------------------

/// A file to download, with a path relative to the Minecraft root (`.minecraft`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadTask {
    /// Destination path relative to the Minecraft root.
    pub path: String,
    /// Source URL.
    pub url: String,
    /// Expected SHA1 hex digest, used for checksum verification when present.
    pub sha1: Option<String>,
    /// Expected file size in bytes when known.
    pub size: Option<u64>,
}

/// Role of a resolved library entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LibraryKind {
    /// Java classpath entry.
    Artifact,
    /// Native library jar that gets extracted into the natives directory.
    Native {
        /// Maven classifier of the native jar (e.g. `natives-windows`).
        classifier: String,
    },
}

/// A library selected for the target platform after rule evaluation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedLibrary {
    /// Original Maven coordinate from the version JSON.
    pub name: String,
    /// Path relative to the Minecraft root, e.g. `libraries/org/lwjgl/...`.
    pub relative_path: String,
    /// Download URL.
    pub url: String,
    /// Expected SHA1 hex digest when available.
    pub sha1: Option<String>,
    /// Expected file size in bytes when available.
    pub size: Option<u64>,
    /// Whether this jar belongs on the classpath or is a native archive.
    pub kind: LibraryKind,
    /// Paths to skip when extracting this native jar (`extract.exclude`).
    pub extract_excludes: Vec<String>,
}

/// Fully resolved vanilla version ready for downloading and launching.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedVersion {
    /// Version being resolved (vanilla Minecraft version id).
    pub id: String,
    /// Version kind (`release`, `snapshot`, ...).
    pub kind: String,
    /// Main Java class to launch.
    pub main_class: String,
    /// Required Java major version (`8` when the manifest does not specify one).
    pub java_major: u32,
    /// Official Mojang runtime component (for example `java-runtime-epsilon`), if specified.
    pub java_component: Option<String>,
    /// Asset index name from `assets` (defaults to `legacy`).
    pub assets: String,
    /// Asset index metadata (URL, sha1, size).
    pub asset_index: Option<AssetIndexRef>,
    /// Log configuration file download metadata, if any.
    pub log_config: Option<LogFile>,
    /// JVM argument template for the log configuration (`-Dlog4j.configurationFile=${path}`).
    pub log_argument: Option<String>,
    /// Client jar download task, if the version has one.
    pub client: Option<DownloadTask>,
    /// Resolved libraries (classpath artifacts and native jars).
    pub libraries: Vec<ResolvedLibrary>,
    /// Modern launch arguments (`game` + `jvm`), if present.
    pub arguments: Option<Arguments>,
    /// Legacy `minecraftArguments` template, if present.
    pub minecraft_arguments: Option<String>,
}

// ---------------------------------------------------------------------------
// Maven
// ---------------------------------------------------------------------------

/// Maven coordinates as used by Minecraft libraries:
/// `group:artifact:version[:classifier][@extension]`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MavenCoordinate {
    /// Maven group id (e.g. `org.lwjgl`).
    pub group: String,
    /// Maven artifact id (e.g. `lwjgl`).
    pub artifact: String,
    /// Maven version (e.g. `3.3.3`).
    pub version: String,
    /// Optional classifier (e.g. `natives-windows`).
    pub classifier: Option<String>,
    /// File extension, default `jar`.
    pub extension: String,
}

// ---------------------------------------------------------------------------
// Launch
// ---------------------------------------------------------------------------

/// Account/session fields substituted into launch arguments.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuthInfo {
    /// Player name (`${auth_player_name}`).
    pub username: String,
    /// Player UUID (`${auth_uuid}`).
    pub uuid: String,
    /// Session token (`${auth_access_token}`).
    pub access_token: String,
    /// `legacy`, `mojang` or `msa` (`${user_type}`).
    pub user_type: String,
    /// OAuth client id (`${clientid}`), may be empty.
    pub client_id: String,
    /// Xbox user id (`${auth_xuid}`), may be empty.
    pub xuid: String,
}

/// Filesystem layout used to build the launch command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchPaths {
    /// Java executable.
    pub java: PathBuf,
    /// Minecraft root (`.minecraft`): contains `libraries/`, `assets/`, `versions/`.
    pub root: PathBuf,
    /// Working directory for the game (`--gameDir`).
    pub game_dir: PathBuf,
    /// Directory where native jars are extracted.
    pub natives_dir: PathBuf,
}

/// Per-launch options used to assemble the Java command line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchOptions {
    /// Version name used for `${version_name}` (falls back to resolved id when empty).
    pub version_name: String,
    /// Version type used for `${version_type}` (`release`, `snapshot`, ...).
    pub version_type: String,
    /// Filesystem layout (java executable, root, game dir, natives dir).
    pub paths: LaunchPaths,
    /// Account/session information.
    pub auth: AuthInfo,
    /// Target platform used for conditional args/features.
    pub platform: Platform,
    /// Optional `-Xmx{ram_mb}M` heap limit inserted at the start of JVM args.
    pub ram_mb: Option<u32>,
    /// Optional custom game resolution; also enables `has_custom_resolution`.
    pub resolution: Option<(u32, u32)>,
    /// Extra JVM arguments appended before the main class.
    pub extra_jvm_args: Vec<String>,
    /// Extra game arguments appended at the end.
    pub extra_game_args: Vec<String>,
    /// Extra classpath entries appended after the version's libraries and client jar.
    pub extra_classpath: Vec<PathBuf>,
}

/// Fully assembled launch command. Use [`LaunchCommand::argv`] to spawn Java.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchCommand {
    /// Java executable path.
    pub java: PathBuf,
    /// Arguments between the java executable and `main_class` (includes `-cp` for modern versions).
    pub jvm_args: Vec<String>,
    /// Fully qualified main class to run.
    pub main_class: String,
    /// Arguments passed to the game after the main class.
    pub game_args: Vec<String>,
    /// Absolute (root-joined) classpath entries in order: artifact libraries, client jar and
    /// extra classpath entries.
    pub classpath: Vec<PathBuf>,
}

// ---------------------------------------------------------------------------
// API client
// ---------------------------------------------------------------------------

/// Synchronous client for Mojang's launcher metadata APIs.
///
/// Uses a `ureq` agent with a 30 second global timeout. All network calls are blocking; call from
/// a worker thread if the UI must stay responsive.
pub struct MinecraftApi {
    pub(crate) agent: ureq::Agent,
    pub(crate) manifest_url: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_version_manifest_and_details_like_mojang_payloads() {
        let manifest: VersionManifest = serde_json::from_value(serde_json::json!({
            "latest": { "release": "1.21.4", "snapshot": "25w02a" },
            "versions": [{
                "id": "1.21.4",
                "type": "release",
                "url": "https://piston-meta.mojang.com/v1/packages/x/1.21.4.json",
                "time": "2024-12-03T10:00:00+00:00",
                "releaseTime": "2024-12-03T10:00:00+00:00",
                "sha1": "abc",
                "complianceLevel": 1
            }]
        }))
        .unwrap();
        assert_eq!(manifest.latest.release, "1.21.4");
        assert_eq!(manifest.versions[0].id, "1.21.4");

        let details: VersionDetails = serde_json::from_value(serde_json::json!({
            "id": "1.21.4",
            "type": "release",
            "mainClass": "net.minecraft.client.main.Main",
            "assets": "19",
            "arguments": {
                "game": ["--username", "${auth_player_name}"],
                "jvm": ["-cp", "${classpath}", {
                    "rules": [{ "action": "allow", "os": { "name": "osx" } }],
                    "value": ["-XstartOnFirstThread"]
                }]
            },
            "javaVersion": { "component": "java-runtime-delta", "majorVersion": 21 }
        }))
        .unwrap();
        assert_eq!(details.java_version.unwrap().major_version, 21);
        let args = details.arguments.unwrap();
        assert_eq!(args.game.len(), 2);
        assert!(matches!(args.jvm[0], Argument::Plain(_)));
        assert!(matches!(args.jvm[2], Argument::Conditional(_)));
    }
}
