#![warn(missing_docs)]

//! Cross-platform scan and download helpers for JDK/JRE runtimes.
//!
//! [`scan_java`] collects every Java home it can find (from `JAVA_HOME`, `PATH` and standard
//! install locations), and [`find_java`] returns the preferred `java` executable, if any.
//! [`download_jre`] downloads and installs a JRE through any [`JreProvider`]; [`Adoptium`]
//! (Eclipse Temurin) is the first built-in provider.

mod download;
mod provider;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub use download::{
    download_jre, download_jre_cancellable, download_jre_cancellable_with_scratch,
    find_java_home, install_jre_archive,
};
pub use provider::{
    Adoptium, DEFAULT_JRE_MAJORS, JreArch, JreOs, JrePlatform, JreProvider, JreRelease,
};

/// Kind of a discovered Java runtime.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum JavaKind {
    /// Full Java Development Kit (has `javac`).
    Jdk,
    /// Runtime-only Java installation.
    Jre,
}

/// One discovered Java installation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JavaInstallation {
    /// Java home directory containing `bin/`.
    pub home: PathBuf,
    /// Full path to the `java` executable (`bin/java` or `bin/java.exe`).
    pub executable: PathBuf,
    /// Whether this installation is a JDK or a JRE.
    pub kind: JavaKind,
    /// Detected major Java version (for example `21` or `17`), when known.
    pub major: Option<u32>,
}

impl JavaInstallation {
    /// Returns `true` when this installation is a JDK.
    pub const fn is_jdk(&self) -> bool {
        matches!(self.kind, JavaKind::Jdk)
    }
}

/// Platform-specific executable file name (`java.exe` on Windows, `java` elsewhere).
pub fn java_executable_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "java.exe"
    } else {
        "java"
    }
}

fn javac_executable_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "javac.exe"
    } else {
        "javac"
    }
}

/// Checks whether `home` looks like a Java home and returns its installation info.
pub fn inspect_java_home(home: &Path) -> Option<JavaInstallation> {
    let bin = home.join("bin");
    let executable = bin.join(java_executable_name());
    if !executable.is_file() {
        return None;
    }
    let kind = if bin.join(javac_executable_name()).is_file() {
        JavaKind::Jdk
    } else {
        JavaKind::Jre
    };
    let major = read_release_major(home).or_else(|| major_from_path(home));
    Some(JavaInstallation {
        home: home.to_path_buf(),
        executable,
        kind,
        major,
    })
}

/// Parses a Java version string into its major version (`21.0.5` -> `21`, `1.8.0_202` -> `8`).
pub fn parse_java_major(version: &str) -> Option<u32> {
    let version = version.trim().trim_matches('"');
    let mut parts = version
        .split(|c: char| !c.is_ascii_digit())
        .filter(|part| !part.is_empty());
    let first: u32 = parts.next()?.parse().ok()?;
    if first == 1 {
        parts.next()?.parse().ok()
    } else {
        Some(first)
    }
}

fn read_release_major(home: &Path) -> Option<u32> {
    let text = fs::read_to_string(home.join("release")).ok()?;
    for line in text.lines() {
        let line = line.trim();
        if let Some(value) = line.strip_prefix("JAVA_VERSION=") {
            return parse_java_major(value);
        }
    }
    None
}

fn major_from_path(home: &Path) -> Option<u32> {
    for component in home.components().rev() {
        let name = component.as_os_str().to_string_lossy().to_ascii_lowercase();
        for token in name.split(|c: char| !c.is_ascii_alphanumeric()) {
            let digits: String = token
                .chars()
                .skip_while(|c| c.is_ascii_alphabetic())
                .take_while(|c| c.is_ascii_digit())
                .collect();
            if let Ok(value) = digits.parse::<u32>()
                && (8..=30).contains(&value)
            {
                return Some(value);
            }
        }
    }
    None
}

fn push_unique(out: &mut Vec<JavaInstallation>, installation: JavaInstallation) {
    if out
        .iter()
        .any(|existing| existing.executable == installation.executable)
    {
        return;
    }
    out.push(installation);
}

pub(crate) fn sorted_child_dirs(root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut children: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_dir())
        .collect();
    children.sort();
    children
}

fn scan_root(root: &Path, depth: usize, out: &mut Vec<JavaInstallation>) {
    if !root.is_dir() {
        return;
    }
    if let Some(installation) = inspect_java_home(root) {
        push_unique(out, installation);
        return;
    }
    if depth == 0 {
        return;
    }
    for child in sorted_child_dirs(root) {
        scan_root(&child, depth - 1, out);
    }
}

/// Directories where Java runtimes are commonly installed on the current platform.
pub fn default_scan_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if cfg!(target_os = "windows") {
        for var in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
            if let Some(base) = env::var_os(var).map(PathBuf::from) {
                let vendors = if var == "LOCALAPPDATA" {
                    vec!["Programs", "Java"]
                } else {
                    vec![
                        "Java",
                        "Eclipse Adoptium",
                        "Eclipse Foundation",
                        "AdoptOpenJDK",
                        "Microsoft",
                        "Zulu",
                        "Amazon Corretto",
                        "BellSoft",
                        "JetBrains",
                    ]
                };
                for vendor in vendors {
                    roots.push(base.join(vendor));
                }
            }
        }
    } else if cfg!(target_os = "macos") {
        roots.push(PathBuf::from("/Library/Java/JavaVirtualMachines"));
        roots.push(PathBuf::from("/System/Library/Java/JavaVirtualMachines"));
        if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
            roots.push(home.join("Library/Java/JavaVirtualMachines"));
            roots.push(home.join(".sdkman/candidates/java"));
        }
    } else {
        roots.push(PathBuf::from("/usr/lib/jvm"));
        roots.push(PathBuf::from("/usr/lib64/jvm"));
        roots.push(PathBuf::from("/usr/java"));
        roots.push(PathBuf::from("/opt/java"));
        roots.push(PathBuf::from("/opt/jdk"));
        if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
            roots.push(home.join(".sdkman/candidates/java"));
            roots.push(home.join(".jdks"));
        }
    }
    roots
}

/// Scans `JAVA_HOME` and `PATH` for Java installations, preserving `JAVA_HOME` first.
pub fn scan_java_env() -> Vec<JavaInstallation> {
    let mut found = Vec::new();
    if let Some(java_home) = env::var_os("JAVA_HOME").map(PathBuf::from)
        && let Some(installation) = inspect_java_home(&java_home)
    {
        push_unique(&mut found, installation);
    }
    if let Some(path) = env::var_os("PATH") {
        for dir in env::split_paths(&path) {
            let candidate = dir.join(java_executable_name());
            if !candidate.is_file() {
                continue;
            }
            let home = dir
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| dir.clone());
            if let Some(installation) = inspect_java_home(&home) {
                push_unique(&mut found, installation);
            } else {
                push_unique(
                    &mut found,
                    JavaInstallation {
                        home: home.clone(),
                        executable: candidate,
                        kind: JavaKind::Jre,
                        major: read_release_major(&home).or_else(|| major_from_path(&home)),
                    },
                );
            }
        }
    }
    found
}

/// Scans the given roots for Java installations.
pub fn scan_java_roots(roots: &[PathBuf]) -> Vec<JavaInstallation> {
    let mut found = Vec::new();
    for root in roots {
        scan_root(root, 3, &mut found);
    }
    sort_installations(&mut found);
    found
}

/// Scans `JAVA_HOME`, `PATH`, standard install locations and `extra_roots` for JDK/JRE
/// installations.
///
/// JDKs are listed before runtime-only JREs; results are deduplicated by executable path.
pub fn scan_java_with_roots(extra_roots: &[PathBuf]) -> Vec<JavaInstallation> {
    let mut found = scan_java_env();
    for root in default_scan_roots().into_iter().chain(extra_roots.iter().cloned()) {
        scan_root(&root, 3, &mut found);
    }
    sort_installations(&mut found);
    found
}

/// Scans `JAVA_HOME`, `PATH` and standard install locations for JDK/JRE installations.
///
/// JDKs are listed before runtime-only JREs; results are deduplicated by executable path.
pub fn scan_java() -> Vec<JavaInstallation> {
    scan_java_with_roots(&[])
}

fn sort_installations(found: &mut [JavaInstallation]) {
    found.sort_by(|a, b| {
        a.kind
            .cmp(&b.kind)
            .then_with(|| a.executable.cmp(&b.executable))
    });
}

/// Returns the preferred `java` executable found by [`scan_java`], if any.
///
/// Prefers a JDK over a runtime-only JRE.
pub fn find_java() -> Option<PathBuf> {
    scan_java().into_iter().next().map(|item| item.executable)
}

/// Returns the preferred `java` executable as a display string, if any.
pub fn find_java_path() -> Option<String> {
    find_java().map(|path| path.to_string_lossy().into_owned())
}

/// Returns the preferred `java` executable matching `major` in `extra_roots`, if any.
///
/// Unlike [`find_java`], this never falls back to a different major version: a Java 17 profile
/// only gets a Java 17 runtime.
pub fn find_java_for_major_in(major: u32, extra_roots: &[PathBuf]) -> Option<PathBuf> {
    scan_java_with_roots(extra_roots)
        .into_iter()
        .find(|installation| installation.major == Some(major))
        .map(|installation| installation.executable)
}

/// Returns the preferred `java` executable matching `major`, if any.
///
/// Unlike [`find_java`], this never falls back to a different major version: a Java 17 profile
/// only gets a Java 17 runtime.
pub fn find_java_for_major(major: u32) -> Option<PathBuf> {
    find_java_for_major_in(major, &[])
}

/// Returns the preferred `java` executable for `major` as a display string, if any.
pub fn find_java_path_for_major(major: u32) -> Option<String> {
    find_java_for_major(major).map(|path| path.to_string_lossy().into_owned())
}

/// Returns the preferred `java` executable in `extra_roots` as a display string, if any.
pub fn find_java_path_in(extra_roots: &[PathBuf]) -> Option<String> {
    scan_java_with_roots(extra_roots)
        .into_iter()
        .next()
        .map(|installation| installation.executable.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_root(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        env::temp_dir().join(format!(
            "less-jre-{name}-{}-{unique}",
            std::process::id()
        ))
    }

    fn fake_home(root: &Path, name: &str, with_javac: bool) -> PathBuf {
        let home = root.join(name);
        let bin = home.join("bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join(java_executable_name()), "").unwrap();
        if with_javac {
            fs::write(bin.join(javac_executable_name()), "").unwrap();
        }
        home
    }

    #[test]
    fn inspects_jdk_and_jre_homes() {
        let root = temp_root("inspect");
        let jdk = fake_home(&root, "jdk-21", true);
        let jre = fake_home(&root, "jre-21", false);

        let jdk_info = inspect_java_home(&jdk).unwrap();
        assert_eq!(jdk_info.kind, JavaKind::Jdk);
        assert!(jdk_info.is_jdk());
        assert_eq!(jdk_info.executable, jdk.join("bin").join(java_executable_name()));

        let jre_info = inspect_java_home(&jre).unwrap();
        assert_eq!(jre_info.kind, JavaKind::Jre);
        assert!(!jre_info.is_jdk());

        assert!(inspect_java_home(&root.join("missing")).is_none());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn scan_roots_finds_nested_installations_and_prefers_jdk() {
        let root = temp_root("scan-roots");
        let jre = fake_home(&root.join("vendor-a"), "jre", false);
        let jdk = fake_home(&root.join("vendor-b"), "jdk", true);

        let found = scan_java_roots(std::slice::from_ref(&root));
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].kind, JavaKind::Jdk);
        assert_eq!(found[0].home, jdk);
        assert_eq!(found[1].home, jre);
        let homes: Vec<_> = found.iter().map(|item| &item.home).collect();
        assert!(homes.contains(&&jre));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detects_major_from_release_file_first_then_path() {
        let root = temp_root("major");
        let jdk = fake_home(&root, "jdk-21", true);
        assert_eq!(inspect_java_home(&jdk).unwrap().major, Some(21));
        fs::write(jdk.join("release"), "JAVA_VERSION=\"17.0.12\"\n").unwrap();
        assert_eq!(inspect_java_home(&jdk).unwrap().major, Some(17));

        assert_eq!(parse_java_major("1.8.0_202"), Some(8));
        assert_eq!(parse_java_major("21.0.5+11"), Some(21));
        assert_eq!(parse_java_major("\"17.0.12\""), Some(17));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn scan_roots_keeps_major_versions_separate() {
        let root = temp_root("majors-scan");
        let java21 = fake_home(&root.join("a"), "runtime-a", false);
        fs::write(java21.join("release"), "JAVA_VERSION=\"21.0.5\"\n").unwrap();
        let java17 = fake_home(&root.join("b"), "runtime-b", true);
        fs::write(java17.join("release"), "JAVA_VERSION=\"17.0.12\"\n").unwrap();

        let found = scan_java_roots(std::slice::from_ref(&root));
        let path_21 = found
            .iter()
            .find(|item| item.major == Some(21))
            .map(|item| item.home.clone());
        let path_17 = found
            .iter()
            .find(|item| item.major == Some(17))
            .map(|item| item.home.clone());
        assert_eq!(path_21.as_deref(), Some(java21.as_path()));
        assert_eq!(path_17.as_deref(), Some(java17.as_path()));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn scan_roots_is_empty_for_missing_directory() {
        let missing = temp_root("missing");
        assert!(scan_java_roots(&[missing]).is_empty());
    }
}
