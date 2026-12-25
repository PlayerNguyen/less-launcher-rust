//! Java runtime resolution and installation under `<root>/runtime`.
//!
//! The launcher first uses the active profile's Java executable when it matches the required
//! major version, then an installed runtime of that major, and finally downloads the official
//! Mojang runtime component (`javaVersion.component`, e.g. `java-runtime-epsilon` for Java 25)
//! into `<root>/runtime/<component>`. If the official runtime manifest has no matching entry,
//! or fails, an Adoptium JRE download is attempted as a fallback.

use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use less_core::LogLevel;
use less_error::{Error, Result};
use less_http_client::HttpClient;
use less_jre::{Adoptium, JrePlatform, JreProvider};
use less_minecraft::DownloadTask;
use less_paths::{AppPaths, safe_join};
use serde::Deserialize;

use crate::download::{download_task, download_url_verified};
use crate::error::{check_cancelled, io_context};
use crate::model::{LaunchRequest, LaunchStage};
use crate::reporter::Reporter;

/// Marker written after a complete official runtime installation.
const COMPLETE_MARKER: &str = ".less-runtime-complete";

#[derive(Clone, Debug, Deserialize)]
struct RuntimeProduct {
    manifest: RuntimeManifestRef,
    #[serde(default)]
    version: Option<RuntimeVersion>,
}

#[derive(Clone, Debug, Deserialize)]
struct RuntimeManifestRef {
    url: String,
    #[serde(default)]
    sha1: Option<String>,
    #[serde(default)]
    size: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
struct RuntimeVersion {
    #[serde(default)]
    name: String,
}

#[derive(Clone, Debug, Deserialize)]
struct RuntimeManifest {
    #[serde(default)]
    files: HashMap<String, RuntimeFile>,
}

#[derive(Clone, Debug, Deserialize)]
struct RuntimeFile {
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    executable: bool,
    #[serde(default)]
    target: Option<String>,
    #[serde(default)]
    downloads: HashMap<String, RuntimeDownload>,
}

#[derive(Clone, Debug, Deserialize)]
struct RuntimeDownload {
    #[serde(default)]
    url: String,
    #[serde(default)]
    sha1: Option<String>,
    #[serde(default)]
    size: Option<u64>,
}

/// Detected major version of an explicit Java executable, if metadata exposes it.
///
/// Follows symlinks (for example `/usr/bin/java` -> `/usr/lib/jvm/java-21/bin/java`) so the
/// required major version check sees the real runtime's `release` file or path name.
fn java_major_for_executable(path: &Path) -> Option<u32> {
    let candidates = [
        path.to_path_buf(),
        std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()),
    ];
    for candidate in candidates {
        if let Some(home) = candidate.parent().and_then(Path::parent)
            && let Some(major) =
                less_jre::inspect_java_home(home).and_then(|installation| installation.major)
        {
            return Some(major);
        }
    }
    None
}

/// Mojang runtime platform keys for the current host, primary first then compatible fallbacks.
///
/// Mojang does not publish all components for every architecture. Notably `jre-legacy`
/// (Java 8) only exists for `mac-os` (x86_64), not `mac-os-arm64`, so Apple Silicon falls back
/// to the x86_64 runtime under Rosetta 2. Windows ARM64 similarly falls back to `windows-x64`.
fn runtime_platform_candidates() -> Vec<&'static str> {
    let os = less_minecraft::Os::current();
    let arch = less_minecraft::Arch::current();
    match (os, arch) {
        (less_minecraft::Os::Windows, less_minecraft::Arch::X64) => vec!["windows-x64"],
        (less_minecraft::Os::Windows, less_minecraft::Arch::Arm64) => {
            vec!["windows-arm64", "windows-x64"]
        }
        (less_minecraft::Os::Windows, less_minecraft::Arch::X86) => vec!["windows-x86"],
        (less_minecraft::Os::MacOs, less_minecraft::Arch::Arm64) => {
            vec!["mac-os-arm64", "mac-os"]
        }
        (less_minecraft::Os::MacOs, less_minecraft::Arch::X64) => vec!["mac-os"],
        (less_minecraft::Os::Linux, less_minecraft::Arch::X64) => vec!["linux"],
        (less_minecraft::Os::Linux, less_minecraft::Arch::X86) => vec!["linux-i386"],
        _ => Vec::new(),
    }
}

#[derive(Clone, Debug)]
struct RuntimeSelection {
    platform_key: &'static str,
    component: String,
    product: RuntimeProduct,
}

/// Picks the best available official runtime product for the requested component/major.
///
/// Empty component arrays are treated as unavailable and fall back to the next compatible
/// platform key (for example `mac-os` for `jre-legacy` on Apple Silicon).
fn select_runtime_product(
    catalog: &HashMap<String, HashMap<String, Vec<RuntimeProduct>>>,
    platforms: &[&'static str],
    requested_component: Option<&str>,
    required_major: u32,
) -> Option<RuntimeSelection> {
    for platform_key in platforms {
        let Some(platform_products) = catalog.get(*platform_key) else {
            continue;
        };
        let component = requested_component
            .filter(|component| !component.trim().is_empty())
            .filter(|component| {
                platform_products
                    .get(*component)
                    .is_some_and(|products| !products.is_empty())
            })
            .map(str::to_string)
            .or_else(|| {
                component_for_major(required_major)
                    .filter(|component| {
                        platform_products
                            .get(*component)
                            .is_some_and(|products| !products.is_empty())
                    })
                    .map(str::to_string)
            });
        let Some(component) = component else {
            continue;
        };
        let Some(product) = platform_products
            .get(&component)
            .and_then(|products| products.first())
            .cloned()
        else {
            continue;
        };
        return Some(RuntimeSelection {
            platform_key,
            component,
            product,
        });
    }
    None
}

fn component_for_major(major: u32) -> Option<&'static str> {
    match major {
        8 => Some("jre-legacy"),
        16 => Some("java-runtime-alpha"),
        17 => Some("java-runtime-gamma"),
        21 => Some("java-runtime-delta"),
        25 => Some("java-runtime-epsilon"),
        _ => None,
    }
}

fn find_java_in_dir(dir: &Path) -> Option<PathBuf> {
    let executable = less_jre::java_executable_name();
    let mut found = Vec::new();
    collect_java_executables(dir, 0, executable, &mut found);
    found.sort_by_key(|path| (path.components().count(), path.to_path_buf()));
    found.into_iter().next()
}

fn collect_java_executables(dir: &Path, depth: usize, executable: &str, out: &mut Vec<PathBuf>) {
    if depth > 8 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            collect_java_executables(&path, depth + 1, executable, out);
        } else if file_type.is_file() || file_type.is_symlink() {
            let parent_is_bin = path
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|name| name == "bin");
            let name_matches = path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name == executable);
            if parent_is_bin && name_matches && path.is_file() {
                out.push(path);
            }
        }
    }
}

fn existing_component_runtime(
    paths: &AppPaths,
    component: &str,
) -> Option<PathBuf> {
    let install_dir = safe_join(&paths.runtime_dir(), component).ok()?;
    if !install_dir.join(COMPLETE_MARKER).is_file() {
        return None;
    }
    find_java_in_dir(&install_dir)
}

fn resolve_link_target(base_rel: &Path, link_rel: &str, target: &str) -> Result<()> {
    if target.is_empty()
        || target.starts_with('/')
        || target.starts_with('\\')
        || Path::new(target).is_absolute()
        || target.contains('\0')
    {
        return Err(Error::InvalidInput(format!(
            "unsafe runtime symlink target: {link_rel} -> {target}"
        )));
    }
    let parent = Path::new(link_rel).parent().unwrap_or_else(|| Path::new(""));
    let mut normalized = PathBuf::new();
    for component in parent.join(target).components() {
        match component {
            Component::Normal(part) => normalized.push(part),
            Component::CurDir => {}
            Component::ParentDir => {
                if !normalized.pop() {
                    return Err(Error::InvalidInput(format!(
                        "runtime symlink escapes root: {link_rel} -> {target}"
                    )));
                }
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(Error::InvalidInput(format!(
                    "unsafe runtime symlink target: {link_rel} -> {target}"
                )));
            }
        }
    }
    if !normalized.starts_with(base_rel) {
        return Err(Error::InvalidInput(format!(
            "runtime symlink escapes runtime directory: {link_rel} -> {target}"
        )));
    }
    Ok(())
}

fn create_runtime_link(link_path: &Path, target: &str) -> Result<()> {
    if let Some(parent) = link_path.parent() {
        fs::create_dir_all(parent)?;
    }
    if link_path.symlink_metadata().is_ok() {
        let _ = fs::remove_file(link_path);
        let _ = fs::remove_dir_all(link_path);
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link_path)?;
    }
    #[cfg(windows)]
    {
        let resolved = link_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(target);
        let result = if resolved.is_dir() {
            std::os::windows::fs::symlink_dir(&resolved, link_path)
        } else {
            std::os::windows::fs::symlink_file(&resolved, link_path)
        };
        if result.is_err() && resolved.is_file() {
            fs::copy(&resolved, link_path)?;
        }
    }
    Ok(())
}

fn install_official_runtime(
    client: &HttpClient,
    paths: &AppPaths,
    request: &LaunchRequest,
    required_major: u32,
    component: Option<&str>,
    verify_every_launch: bool,
    cancel: &AtomicBool,
    reporter: &mut Reporter,
) -> Result<Option<PathBuf>> {
    let platform_candidates = runtime_platform_candidates();
    let Some(primary_platform) = platform_candidates.first().copied() else {
        return Ok(None);
    };
    reporter.log(
        LogLevel::Info,
        format!("[Runtime] Resolving official Minecraft runtime for Java {required_major}..."),
    );
    let catalog_url = &request.endpoints.java_runtime_manifest_url;
    let catalog: HashMap<String, HashMap<String, Vec<RuntimeProduct>>> =
        client.get_json_verified(catalog_url, None, None)?;
    let Some(selection) = select_runtime_product(
        &catalog,
        &platform_candidates,
        component,
        required_major,
    ) else {
        reporter.log(
            LogLevel::Warn,
            format!(
                "[Runtime] Official runtime catalog has no component for Java {required_major} on {primary_platform}"
            ),
        );
        return Ok(None);
    };
    if selection.platform_key != primary_platform {
        reporter.log(
            LogLevel::Warn,
            format!(
                "[Runtime] No native Java {required_major} runtime for {primary_platform}; using {} runtime (x86_64 emulation/Rosetta 2 required on Apple Silicon)",
                selection.platform_key
            ),
        );
    }
    let component = selection.component;
    let product = selection.product;
    if !verify_every_launch
        && let Some(existing) = existing_component_runtime(paths, &component)
    {
        reporter.log(
            LogLevel::Info,
            format!("[Runtime] Using installed Java {required_major} at {}", existing.display()),
        );
        return Ok(Some(existing));
    }
    let version_label = product
        .version
        .as_ref()
        .map(|version| version.name.clone())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| component.clone());
    reporter.log(
        LogLevel::Info,
        format!(
            "[Runtime] Downloading Java {required_major} runtime ({component} {version_label})..."
        ),
    );
    let manifest: RuntimeManifest = client.get_json_verified(
        &product.manifest.url,
        product.manifest.sha1.as_deref(),
        product.manifest.size,
    )?;
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;

    let base_rel = format!("runtime/{component}");
    let base_rel_path = PathBuf::from(&base_rel);
    let install_dir = safe_join(&paths.runtime_dir(), &component)?;
    fs::create_dir_all(&install_dir)?;

    let mut file_tasks = Vec::new();
    let mut links = Vec::new();
    let mut executable_files = Vec::new();
    for (name, file) in &manifest.files {
        if name.starts_with('/') || name.contains('\\') || name.contains('\0') {
            return Err(Error::InvalidInput(format!(
                "unsafe runtime manifest path: {name}"
            )));
        }
        let relative_path = format!("{base_rel}/{name}");
        // Validate both traversal and final location under the AppData root.
        let target = safe_join(paths.root(), &relative_path)?;
        match file.kind.as_str() {
            "directory" => {
                fs::create_dir_all(&target)
                    .map_err(|err| io_context("cannot create runtime directory", &target, &err))?;
            }
            "link" => {
                let link_target = file.target.as_deref().ok_or_else(|| {
                    Error::InvalidInput(format!("runtime link {name} is missing a target"))
                })?;
                resolve_link_target(&base_rel_path, &relative_path, link_target)?;
                links.push((target, link_target.to_string()));
            }
            "file" => {
                let raw = file.downloads.get("raw").ok_or_else(|| {
                    Error::InvalidInput(format!("runtime file {name} has no raw download"))
                })?;
                if raw.url.is_empty() {
                    return Err(Error::InvalidInput(format!(
                        "runtime file {name} has an empty download URL"
                    )));
                }
                file_tasks.push(DownloadTask {
                    path: relative_path.clone(),
                    url: raw.url.clone(),
                    sha1: raw.sha1.clone(),
                    size: raw.size,
                });
                if file.executable {
                    executable_files.push(target);
                }
            }
            other => {
                reporter.log(
                    LogLevel::Warn,
                    format!("[Runtime] Skipping unknown runtime entry type {other} for {name}"),
                );
            }
        }
    }

    let runtime_bytes = file_tasks.iter().filter_map(|task| task.size).sum::<u64>();
    reporter.add_total(runtime_bytes);
    reporter.set_stage(LaunchStage::Downloading, true);
    reporter.emit(true);
    for task in &file_tasks {
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        download_task(
            client,
            paths,
            task,
            cancel,
            verify_every_launch,
            reporter,
        )?;
    }

    reporter.set_stage(LaunchStage::Installing, true);
    reporter.emit(true);
    #[cfg(unix)]
    for executable in &executable_files {
        if executable.is_file() {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(executable, fs::Permissions::from_mode(0o755))
                .map_err(|err| io_context("cannot mark runtime executable", executable, &err))?;
        }
    }
    #[cfg(not(unix))]
    let _ = &executable_files;

    for (link_path, target) in links {
        create_runtime_link(&link_path, &target)?;
    }
    fs::write(install_dir.join(COMPLETE_MARKER), b"complete")?;
    let executable = find_java_in_dir(&install_dir).ok_or_else(|| {
        Error::NotFound(format!(
            "java executable inside official runtime {component} (expected bin/{})",
            less_jre::java_executable_name()
        ))
    })?;
    reporter.log(
        LogLevel::Info,
        format!(
            "[Runtime] Installed Java {required_major} at {}",
            executable.display()
        ),
    );
    Ok(Some(executable))
}

fn install_adoptium_runtime(
    client: &HttpClient,
    paths: &AppPaths,
    request: &LaunchRequest,
    required_major: u32,
    cancel: &AtomicBool,
    reporter: &mut Reporter,
) -> Result<PathBuf> {
    reporter.log(
        LogLevel::Info,
        format!("[Runtime] Downloading Java {required_major} runtime from Adoptium..."),
    );
    let provider = Adoptium::with_base_url(&request.endpoints.adoptium_api_base_url);
    let release = provider.resolve(required_major, JrePlatform::current())?;
    let archive = paths
        .scratch_path(&format!("jre-{required_major}"))
        .with_extension("archive");
    let result = (|| -> Result<PathBuf> {
        download_url_verified(
            client,
            &archive,
            &release.download_url,
            None,
            release.checksum.as_deref(),
            cancel,
            reporter,
        )?;
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        reporter.set_stage(LaunchStage::Extracting, true);
        reporter.emit(true);
        let installation = less_jre::install_jre_archive(
            &archive,
            required_major,
            provider.id(),
            &paths.runtime_dir(),
            &paths.cache_tmp_dir(),
            Some(cancel),
        )?;
        reporter.set_stage(LaunchStage::Installing, true);
        reporter.emit(true);
        reporter.log(
            LogLevel::Info,
            format!(
                "[Runtime] Installed Java {required_major} at {}",
                installation.executable.display()
            ),
        );
        Ok(installation.executable)
    })();
    let _ = fs::remove_file(&archive);
    result
}

/// Resolves the Java executable to use for a launch requiring `required_major`.
pub fn resolve_java_runtime(
    client: &HttpClient,
    paths: &AppPaths,
    request: &LaunchRequest,
    required_major: u32,
    java_component: Option<&str>,
    cancel: &AtomicBool,
    reporter: &mut Reporter,
) -> Result<PathBuf> {
    reporter.set_stage(LaunchStage::Preparing, true);
    reporter.log(
        LogLevel::Info,
        format!("[Runtime] Preparing Java {required_major}..."),
    );

    if let Some(path) = &request.java_path {
        if path.is_file() {
            let detected = java_major_for_executable(path);
            if detected.is_none() || detected == Some(required_major) {
                reporter.log(
                    LogLevel::Info,
                    format!("[Runtime] Using configured Java at {}", path.display()),
                );
                return Ok(path.clone());
            }
            reporter.log(
                LogLevel::Warn,
                format!(
                    "[Runtime] Configured Java is major {}, Minecraft requires Java {required_major}; looking for Java {required_major} instead",
                    detected.unwrap_or_default()
                ),
            );
        }
    }

    if request.verify_every_launch {
        // Re-verification mode: skip AppData runtime shortcuts so official file hashes are checked.
        if let Some(found) = less_jre::find_java_for_major(required_major) {
            reporter.log(
                LogLevel::Info,
                format!(
                    "[Runtime] Found system Java {required_major} at {}",
                    found.display()
                ),
            );
            return Ok(found);
        }
    } else {
        if let Some(component) = java_component.filter(|component| !component.trim().is_empty()) {
            if let Some(existing) = existing_component_runtime(paths, component) {
                reporter.log(
                    LogLevel::Info,
                    format!(
                        "[Runtime] Using installed Java {required_major} at {}",
                        existing.display()
                    ),
                );
                return Ok(existing);
            }
        }
        if let Some(component) = component_for_major(required_major)
            && let Some(existing) = existing_component_runtime(paths, component)
        {
            reporter.log(
                LogLevel::Info,
                format!(
                    "[Runtime] Using installed Java {required_major} at {}",
                    existing.display()
                ),
            );
            return Ok(existing);
        }

        let runtime_root = paths.runtime_dir();
        if let Some(found) = less_jre::scan_java_roots(std::slice::from_ref(&runtime_root))
            .into_iter()
            .find(|installation| installation.major == Some(required_major))
            .map(|installation| installation.executable)
        {
            reporter.log(
                LogLevel::Info,
                format!(
                    "[Runtime] Found managed Java {required_major} at {}",
                    found.display()
                ),
            );
            return Ok(found);
        }
        if let Some(found) = less_jre::find_java_for_major(required_major) {
            reporter.log(
                LogLevel::Info,
                format!(
                    "[Runtime] Found system Java {required_major} at {}",
                    found.display()
                ),
            );
            return Ok(found);
        }
    }

    check_cancelled(|| cancel.load(Ordering::SeqCst))?;
    let official = install_official_runtime(
        client,
        paths,
        request,
        required_major,
        java_component,
        request.verify_every_launch,
        cancel,
        reporter,
    );
    match official {
        Ok(Some(path)) => Ok(path),
        Ok(None) => {
            reporter.log(
                LogLevel::Warn,
                "[Runtime] Official runtime unavailable; falling back to Adoptium",
            );
            install_adoptium_runtime(client, paths, request, required_major, cancel, reporter)
        }
        Err(official_error) => {
            reporter.log(
                LogLevel::Warn,
                format!(
                    "[Runtime] Official runtime download failed ({official_error}); trying Adoptium fallback"
                ),
            );
            match install_adoptium_runtime(client, paths, request, required_major, cancel, reporter)
            {
                Ok(path) => Ok(path),
                Err(adoptium_error) => Err(Error::Other(format!(
                    "could not prepare Java {required_major}: official Mojang runtime failed ({official_error}); Adoptium fallback failed ({adoptium_error})"
                ))),
            }
        }
    }
}

/// Checks that a Java executable exists, returning a clear error when missing.
pub fn ensure_java_executable(path: &Path) -> Result<()> {
    if path.is_file() {
        Ok(())
    } else {
        Err(Error::NotFound(format!(
            "Java executable {} (set it in Settings or download a runtime)",
            path.display()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use less_core::seed_instances;

    fn test_root(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "less-launch-runtime-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    fn resolve_in_test(paths: &AppPaths, request: &LaunchRequest, major: u32) -> PathBuf {
        let cancel = AtomicBool::new(false);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut reporter =
            Reporter::new(tx, crate::LaunchPhase::Preparing, LaunchStage::Preparing);
        resolve_java_runtime(
            &HttpClient::new(),
            paths,
            request,
            major,
            None,
            &cancel,
            &mut reporter,
        )
        .unwrap()
    }

    #[test]
    fn platform_key_and_component_mapping_cover_desktop_targets() {
        assert!(!runtime_platform_candidates().is_empty());
        assert_eq!(component_for_major(25), Some("java-runtime-epsilon"));
        assert_eq!(component_for_major(21), Some("java-runtime-delta"));
    }

    #[test]
    fn jre_legacy_falls_back_to_x64_runtime_on_apple_silicon() {
        let mut arm64 = HashMap::new();
        arm64.insert("jre-legacy".to_string(), Vec::new());
        let mut x64 = HashMap::new();
        x64.insert(
            "jre-legacy".to_string(),
            vec![RuntimeProduct {
                manifest: RuntimeManifestRef {
                    url: "https://example.invalid/jre8.json".into(),
                    sha1: Some("abc".into()),
                    size: Some(10),
                },
                version: Some(RuntimeVersion {
                    name: "8u74".into(),
                }),
            }],
        );
        let catalog = HashMap::from([
            ("mac-os-arm64".to_string(), arm64),
            ("mac-os".to_string(), x64),
        ]);
        let selected = select_runtime_product(
            &catalog,
            &["mac-os-arm64", "mac-os"],
            Some("jre-legacy"),
            8,
        )
        .unwrap();
        assert_eq!(selected.platform_key, "mac-os");
        assert_eq!(selected.component, "jre-legacy");
        assert_eq!(selected.product.version.unwrap().name, "8u74");

        // Native arm64 runtimes still win when present.
        let mut arm64_native = HashMap::new();
        arm64_native.insert(
            "java-runtime-epsilon".to_string(),
            vec![RuntimeProduct {
                manifest: RuntimeManifestRef {
                    url: "https://example.invalid/jre25.json".into(),
                    sha1: None,
                    size: None,
                },
                version: None,
            }],
        );
        let catalog = HashMap::from([("mac-os-arm64".to_string(), arm64_native)]);
        let selected = select_runtime_product(
            &catalog,
            &["mac-os-arm64", "mac-os"],
            Some("java-runtime-epsilon"),
            25,
        )
        .unwrap();
        assert_eq!(selected.platform_key, "mac-os-arm64");
    }

    #[test]
    fn link_targets_must_stay_inside_runtime_directory() {
        let base = Path::new("runtime/java-runtime-epsilon");
        assert!(
            resolve_link_target(
                base,
                "runtime/java-runtime-epsilon/legal/x",
                "../java.base/x"
            )
            .is_ok()
        );
        assert!(
            resolve_link_target(base, "runtime/java-runtime-epsilon/x", "../../../outside")
                .is_err()
        );
        assert!(resolve_link_target(base, "runtime/java-runtime-epsilon/x", "/etc/passwd").is_err());
    }

    #[test]
    fn uses_explicit_fake_java_without_network() {
        let root = test_root("explicit");
        let paths = AppPaths::from_root(&root).unwrap();
        let java_dir = root.join("fake-jdk/bin");
        fs::create_dir_all(&java_dir).unwrap();
        let java = java_dir.join(less_jre::java_executable_name());
        fs::write(&java, b"#!/bin/sh\nexit 0\n").unwrap();
        let instance = seed_instances().remove(0);
        let request = LaunchRequest::new(instance, crate::LaunchAuth::offline("Steve", "uuid"))
            .with_java_path(&java);
        let resolved = resolve_in_test(&paths, &request, 21);
        assert_eq!(resolved, java);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn picks_installed_runtime_matching_required_major_when_explicit_mismatches() {
        let root = test_root("major");
        let paths = AppPaths::from_root(&root).unwrap();
        let old_bin = root.join("other/bin");
        fs::create_dir_all(&old_bin).unwrap();
        let old_java = old_bin.join(less_jre::java_executable_name());
        fs::write(&old_java, b"old").unwrap();
        fs::write(root.join("other/release"), "JAVA_VERSION=\"21.0.1\"\n").unwrap();

        let runtime_bin = root.join("runtime/adoptium/java-25/bin");
        fs::create_dir_all(&runtime_bin).unwrap();
        let runtime_java = runtime_bin.join(less_jre::java_executable_name());
        fs::write(&runtime_java, b"new").unwrap();
        fs::write(
            root.join("runtime/adoptium/java-25/release"),
            "JAVA_VERSION=\"25.0.1\"\n",
        )
        .unwrap();

        let instance = seed_instances().remove(0);
        let request = LaunchRequest::new(instance, crate::LaunchAuth::offline("Steve", "uuid"))
            .with_java_path(&old_java);
        let resolved = resolve_in_test(&paths, &request, 25);
        assert_eq!(resolved, runtime_java);
        let _ = fs::remove_dir_all(&root);
    }
}
