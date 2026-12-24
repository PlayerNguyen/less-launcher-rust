//! Version resolution: evaluates rules, resolves libraries/natives and creates download tasks.

use std::collections::HashSet;

use crate::assets::asset_index_task;
use crate::endpoints::LIBRARIES_BASE_URL;
use crate::error::{Error, Result};
use crate::maven::MavenCoordinate;
use crate::model::{Arguments, AssetIndexRef, DownloadInfo, Library, VersionDetails, VersionDownloads};
use crate::platform::Platform;
use crate::rules::allows;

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
    /// Asset index name from `assets` (defaults to `legacy`).
    pub assets: String,
    /// Asset index metadata (URL, sha1, size).
    pub asset_index: Option<AssetIndexRef>,
    /// Client jar download task, if the version has one.
    pub client: Option<DownloadTask>,
    /// Resolved libraries (classpath artifacts and native jars).
    pub libraries: Vec<ResolvedLibrary>,
    /// Modern launch arguments (`game` + `jvm`), if present.
    pub arguments: Option<Arguments>,
    /// Legacy `minecraftArguments` template, if present.
    pub minecraft_arguments: Option<String>,
}

impl ResolvedVersion {
    /// Libraries that belong on the Java classpath (native jars excluded).
    pub fn artifact_libraries(&self) -> impl Iterator<Item = &ResolvedLibrary> {
        self.libraries
            .iter()
            .filter(|lib| matches!(lib.kind, LibraryKind::Artifact))
    }

    /// Native library jars that need to be extracted into the natives directory.
    pub fn native_libraries(&self) -> impl Iterator<Item = &ResolvedLibrary> {
        self.libraries
            .iter()
            .filter(|lib| matches!(lib.kind, LibraryKind::Native { .. }))
    }

    /// Asset index id used for `--assetIndex` (falls back to `assets`).
    pub fn asset_index_id(&self) -> &str {
        self.asset_index
            .as_ref()
            .map(|index| index.id.as_str())
            .unwrap_or(&self.assets)
    }

    /// Download tasks for the client jar, all resolved libraries and the asset index file.
    ///
    /// Asset objects are not included; fetch the index and call [`crate::assets::asset_tasks`]
    /// for those.
    pub fn download_tasks(&self) -> Vec<DownloadTask> {
        let mut tasks = Vec::new();
        if let Some(client) = &self.client {
            tasks.push(client.clone());
        }
        for lib in &self.libraries {
            tasks.push(DownloadTask {
                path: lib.relative_path.clone(),
                url: lib.url.clone(),
                sha1: lib.sha1.clone(),
                size: lib.size,
            });
        }
        if let Some(index) = &self.asset_index {
            tasks.push(asset_index_task(index));
        }
        tasks
    }
}

/// Merges a child version with its parent base version.
///
/// - Child fields such as `main_class`, `assets`, `asset_index` and downloads override the parent.
/// - Child libraries win over parent libraries with the same `group:artifact:classifier`;
///   remaining parent libraries are appended.
/// - Arguments are concatenated parent-first then child.
/// - `inherits_from` is cleared and the inherited client jar id is recorded.
pub fn merge_child_with_parent(parent: &VersionDetails, child: &VersionDetails) -> VersionDetails {
    let mut libraries = child.libraries.clone();
    for parent_lib in &parent.libraries {
        let key = library_key(parent_lib);
        if !libraries.iter().any(|lib| library_key(lib) == key) {
            libraries.push(parent_lib.clone());
        }
    }

    let arguments = match (&parent.arguments, &child.arguments) {
        (None, None) => None,
        (parent_args, child_args) => {
            let mut game = Vec::new();
            let mut jvm = Vec::new();
            if let Some(args) = parent_args {
                game.extend(args.game.iter().cloned());
                jvm.extend(args.jvm.iter().cloned());
            }
            if let Some(args) = child_args {
                game.extend(args.game.iter().cloned());
                jvm.extend(args.jvm.iter().cloned());
            }
            Some(Arguments { game, jvm })
        }
    };

    VersionDetails {
        id: child.id.clone(),
        kind: if child.kind.is_empty() { parent.kind.clone() } else { child.kind.clone() },
        time: child.time.clone().or_else(|| parent.time.clone()),
        release_time: child.release_time.clone().or_else(|| parent.release_time.clone()),
        main_class: if child.main_class.is_empty() {
            parent.main_class.clone()
        } else {
            child.main_class.clone()
        },
        inherits_from: None,
        assets: child.assets.clone().or_else(|| parent.assets.clone()),
        asset_index: child.asset_index.clone().or_else(|| parent.asset_index.clone()),
        downloads: merge_downloads(&parent.downloads, &child.downloads),
        java_version: child.java_version.clone().or_else(|| parent.java_version.clone()),
        libraries,
        arguments,
        minecraft_arguments: child
            .minecraft_arguments
            .clone()
            .or_else(|| parent.minecraft_arguments.clone()),
        minimum_launcher_version: child.minimum_launcher_version.or(parent.minimum_launcher_version),
        compliance_level: child.compliance_level.or(parent.compliance_level),
        client_jar_id: if child.downloads.client.is_some() {
            Some(child.id.clone())
        } else if parent.downloads.client.is_some() {
            Some(
                parent
                    .client_jar_id
                    .clone()
                    .unwrap_or_else(|| parent.id.clone()),
            )
        } else {
            None
        },
    }
}

fn merge_downloads(parent: &VersionDownloads, child: &VersionDownloads) -> VersionDownloads {
    VersionDownloads {
        client: child.client.clone().or_else(|| parent.client.clone()),
        client_mappings: child.client_mappings.clone().or_else(|| parent.client_mappings.clone()),
        server: child.server.clone().or_else(|| parent.server.clone()),
        server_mappings: child.server_mappings.clone().or_else(|| parent.server_mappings.clone()),
    }
}

fn library_key(lib: &Library) -> String {
    match MavenCoordinate::parse(&lib.name) {
        Ok(coord) => format!(
            "{}:{}:{}",
            coord.group,
            coord.artifact,
            coord.classifier.as_deref().unwrap_or("")
        ),
        Err(_) => lib.name.clone(),
    }
}

/// Follows `inheritsFrom` starting from `root`, fetching parents through `fetch_parent`, and
/// returns the merged version with `inherits_from` cleared.
pub fn resolve_inheritance<F>(root: VersionDetails, mut fetch_parent: F) -> Result<VersionDetails>
where
    F: FnMut(&str) -> Result<VersionDetails>,
{
    let mut seen = HashSet::new();
    if !root.id.is_empty() {
        seen.insert(root.id.clone());
    }
    let mut chain = vec![root];
    loop {
        let parent_id = chain.last().and_then(|v| v.inherits_from.clone());
        let Some(parent_id) = parent_id else {
            break;
        };
        if !seen.insert(parent_id.clone()) {
            return Err(Error::InheritanceCycle(parent_id));
        }
        let parent = fetch_parent(&parent_id)?;
        let mut parent = parent;
        if parent.id.is_empty() {
            parent.id = parent_id;
        }
        chain.push(parent);
    }
    let mut merged = chain.pop().expect("chain always contains root");
    while let Some(child) = chain.pop() {
        merged = merge_child_with_parent(&merged, &child);
    }
    Ok(merged)
}

/// Resolves libraries, natives, downloads and launch metadata for a platform.
///
/// Libraries failing [`crate::rules::allows`] are skipped. Native classifier templates replace
/// `${arch}` with the platform bit width (`32` or `64`) and each resolved jar path is deduplicated.
/// Client jar and asset index download tasks are also prepared here.
pub fn resolve_version(details: &VersionDetails, platform: &Platform) -> Result<ResolvedVersion> {
    let mut libraries = Vec::new();
    let mut seen = HashSet::new();

    for lib in &details.libraries {
        if !allows(lib.rules.as_deref(), platform) {
            continue;
        }
        let coord = MavenCoordinate::parse(&lib.name).ok();
        let repo_base = lib
            .url
            .as_deref()
            .unwrap_or(LIBRARIES_BASE_URL)
            .trim_end_matches('/')
            .to_string();
        let native_classifier = native_classifier(lib, platform);

        // Native classifier jar.
        if let Some(classifier) = &native_classifier {
            let path_opt = coord.as_ref().map(|c| {
                let mut native_coord = c.clone();
                native_coord.classifier = Some(classifier.clone());
                native_coord.path()
            });
            let path = path_opt.unwrap_or_else(|| format!("{}/{}", lib.name, classifier));
            let info = lib.downloads.classifiers.get(classifier);
            let url = info
                .map(|i| i.url.clone())
                .filter(|u| !u.is_empty())
                .unwrap_or_else(|| format!("{repo_base}/{path}"));
            push_library(
                &mut libraries,
                &mut seen,
                lib,
                &path,
                url,
                info,
                LibraryKind::Native { classifier: classifier.clone() },
            );
        }

        // Regular java artifact.
        if let Some(artifact) = &lib.downloads.artifact {
            let path = coord
                .as_ref()
                .map(MavenCoordinate::path)
                .unwrap_or_else(|| format!("libraries/{}", lib.name));
            let url = if artifact.url.is_empty() {
                format!("{repo_base}/{path}")
            } else {
                artifact.url.clone()
            };
            push_library(&mut libraries, &mut seen, lib, &path, url, Some(artifact), LibraryKind::Artifact);
        } else if native_classifier.is_none()
            && let Some(coord) = &coord
        {
            let path = coord.path();
            let url = format!("{repo_base}/{path}");
            push_library(&mut libraries, &mut seen, lib, &path, url, None, LibraryKind::Artifact);
        }
    }

    let jar_id = details.client_jar_id.as_deref().unwrap_or(&details.id);
    let client = details.downloads.client.as_ref().and_then(|info| {
        if info.url.is_empty() {
            None
        } else {
            Some(DownloadTask {
                path: format!("versions/{jar_id}/{jar_id}.jar"),
                url: info.url.clone(),
                sha1: info.sha1.clone(),
                size: info.size,
            })
        }
    });

    Ok(ResolvedVersion {
        id: details.id.clone(),
        kind: details.kind.clone(),
        main_class: details.main_class.clone(),
        java_major: details.java_version.as_ref().map(|j| j.major_version).unwrap_or(8),
        assets: details.assets.clone().unwrap_or_else(|| "legacy".to_string()),
        asset_index: details.asset_index.clone(),
        client,
        libraries,
        arguments: details.arguments.clone(),
        minecraft_arguments: details.minecraft_arguments.clone(),
    })
}

fn native_classifier(lib: &Library, platform: &Platform) -> Option<String> {
    let template = lib.natives.get(platform.os.rule_name())?;
    Some(template.replace("${arch}", platform.arch.bits()))
}

fn push_library(
    libraries: &mut Vec<ResolvedLibrary>,
    seen: &mut HashSet<String>,
    lib: &Library,
    maven_path: &str,
    url: String,
    info: Option<&DownloadInfo>,
    kind: LibraryKind,
) {
    let relative_path = format!("libraries/{maven_path}");
    if !seen.insert(relative_path.clone()) {
        return;
    }
    libraries.push(ResolvedLibrary {
        name: lib.name.clone(),
        relative_path,
        url,
        sha1: info.and_then(|i| i.sha1.clone()),
        size: info.and_then(|i| i.size),
        kind,
        extract_excludes: lib.extract.exclude.clone(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;

    fn version_json() -> VersionDetails {
        serde_json::from_value(serde_json::json!({
            "id": "1.21.4",
            "type": "release",
            "mainClass": "net.minecraft.client.main.Main",
            "assets": "19",
            "assetIndex": {
                "id": "19",
                "sha1": "abc",
                "size": 42,
                "totalSize": 100,
                "url": "https://piston-meta.mojang.com/assets/19.json"
            },
            "javaVersion": { "component": "java-runtime-delta", "majorVersion": 21 },
            "downloads": {
                "client": {
                    "sha1": "client-sha",
                    "size": 123,
                    "url": "https://piston-data.mojang.com/client.jar"
                }
            },
            "libraries": [
                {
                    "name": "com.example:common:1.0",
                    "downloads": {
                        "artifact": {
                            "sha1": "sha-common",
                            "size": 10,
                            "url": "https://libraries.minecraft.net/com/example/common/1.0/common-1.0.jar"
                        }
                    }
                },
                {
                    "name": "org.lwjgl:lwjgl:3.3.3",
                    "downloads": {
                        "artifact": {
                            "sha1": "sha-lwjgl",
                            "size": 20,
                            "url": "https://libraries.minecraft.net/org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar"
                        },
                        "classifiers": {
                            "natives-windows": {
                                "sha1": "sha-win",
                                "size": 30,
                                "url": "https://libraries.minecraft.net/org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows.jar"
                            }
                        }
                    },
                    "natives": {
                        "windows": "natives-windows",
                        "osx": "natives-macos",
                        "linux": "natives-linux"
                    }
                },
                {
                    "name": "com.example:linux-only:1.0",
                    "rules": [{ "action": "allow", "os": { "name": "linux" } }],
                    "downloads": {
                        "artifact": {
                            "sha1": "sha-linux",
                            "size": 5,
                            "url": "https://libraries.minecraft.net/com/example/linux-only/1.0/linux-only-1.0.jar"
                        }
                    }
                },
                {
                    "name": "net.fabricmc:fabric-loader:0.16.9",
                    "url": "https://maven.fabricmc.net/",
                    "downloads": {
                        "artifact": {
                            "sha1": "sha-fabric",
                            "size": 40,
                            "url": "https://maven.fabricmc.net/net/fabricmc/fabric-loader/0.16.9/fabric-loader-0.16.9.jar"
                        }
                    }
                }
            ]
        }))
        .unwrap()
    }

    #[test]
    fn resolves_libraries_natives_and_downloads() {
        let details = version_json();
        let resolved = resolve_version(&details, &Platform::windows()).unwrap();
        assert_eq!(resolved.id, "1.21.4");
        assert_eq!(resolved.main_class, "net.minecraft.client.main.Main");
        assert_eq!(resolved.java_major, 21);
        assert_eq!(resolved.asset_index_id(), "19");
        assert_eq!(resolved.artifact_libraries().count(), 3);
        assert_eq!(resolved.native_libraries().count(), 1);
        assert!(!resolved.libraries.iter().any(|l| l.name.contains("linux-only")));
        assert!(resolved
            .artifact_libraries()
            .any(|l| l.relative_path == "libraries/com/example/common/1.0/common-1.0.jar"));

        let tasks = resolved.download_tasks();
        assert!(tasks.iter().any(|t| t.path == "versions/1.21.4/1.21.4.jar"));
        assert!(tasks.iter().any(|t| t.path == "assets/indexes/19.json"));
        assert!(tasks
            .iter()
            .any(|t| t.path == "libraries/org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows.jar"));
    }

    #[test]
    fn resolves_linux_only_rules_on_linux() {
        let resolved = resolve_version(&version_json(), &Platform::linux()).unwrap();
        assert!(resolved.artifact_libraries().any(|l| l.name.contains("linux-only")));
        assert!(resolved.native_libraries().all(|l| matches!(&l.kind, LibraryKind::Native { classifier } if classifier == "natives-linux")));
    }

    #[test]
    fn merges_inherited_profile_and_resolves_chain() {
        let parent: VersionDetails = serde_json::from_value(serde_json::json!({
            "id": "1.21.4",
            "type": "release",
            "mainClass": "net.minecraft.client.main.Main",
            "assets": "19",
            "libraries": [
                { "name": "com.example:base:1.0" },
                { "name": "com.example:override:1.0" }
            ],
            "arguments": { "game": ["--version", "${version_name}"], "jvm": ["-cp", "${classpath}"] }
        }))
        .unwrap();
        let child: VersionDetails = serde_json::from_value(serde_json::json!({
            "id": "fabric-loader-0.16.9-1.21.4",
            "inheritsFrom": "1.21.4",
            "mainClass": "net.fabricmc.loader.impl.launch.knot.KnotClient",
            "libraries": [
                { "name": "net.fabricmc:fabric-loader:0.16.9", "url": "https://maven.fabricmc.net/" },
                { "name": "com.example:override:2.0" }
            ],
            "arguments": { "game": ["--fabric"] }
        }))
        .unwrap();

        let merged = resolve_inheritance(child.clone(), |id| {
            if id == "1.21.4" {
                Ok(parent.clone())
            } else {
                Err(Error::VersionNotFound(id.to_string()))
            }
        })
        .unwrap();
        assert_eq!(merged.id, "fabric-loader-0.16.9-1.21.4");
        assert_eq!(merged.main_class, "net.fabricmc.loader.impl.launch.knot.KnotClient");
        assert_eq!(merged.assets.as_deref(), Some("19"));
        assert!(merged.inherits_from.is_none());
        let names: Vec<&str> = merged.libraries.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names, vec![
            "net.fabricmc:fabric-loader:0.16.9",
            "com.example:override:2.0",
            "com.example:base:1.0"
        ]);
        let args = merged.arguments.unwrap();
        assert_eq!(args.game.len(), 3);
        assert_eq!(args.jvm.len(), 2);
    }

    #[test]
    fn detects_inheritance_cycles() {
        let root: VersionDetails = serde_json::from_value(serde_json::json!({
            "id": "a",
            "inheritsFrom": "b"
        }))
        .unwrap();
        let err = resolve_inheritance(root, |id| {
            serde_json::from_value(serde_json::json!({ "id": id, "inheritsFrom": "a" })).map_err(Into::into)
        });
        assert!(matches!(err, Err(Error::InheritanceCycle(_))));
    }
}
