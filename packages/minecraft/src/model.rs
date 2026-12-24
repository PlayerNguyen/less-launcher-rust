//! Mojang launcher JSON models (version manifest, version details, libraries, rules, assets).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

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
