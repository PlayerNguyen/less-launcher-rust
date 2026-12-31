//! Provider project version metadata and downloadable files.

/// One downloadable file of a project version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceFile {
    /// File name written inside the target instance folder.
    pub filename: String,
    /// Direct download URL.
    pub url: String,
    /// Whether the provider marks this as the primary file.
    pub primary: bool,
    /// Expected file size in bytes.
    pub size: u64,
    /// Expected SHA-1 hex digest, when provided.
    pub sha1: Option<String>,
}

impl ResourceFile {
/// Picks the primary file or the first available file.
/// # Arguments
/// * `files` - Input value.
/// # Returns
/// A reference to the best file, if any.
/// # Examples
/// ```rust,ignore
/// let _ = best_file(files);
/// ```
    pub fn best_file(files: &[ResourceFile]) -> Option<&ResourceFile> {
        files
            .iter()
            .find(|file| file.primary)
            .or_else(|| files.first())
    }
}

/// One published version of a resource project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectVersion {
    /// Provider version id.
    pub id: String,
    /// Display name of the version.
    pub name: String,
    /// Modrinth-style version number.
    pub version_number: String,
    /// Supported Minecraft versions.
    pub game_versions: Vec<String>,
    /// Supported loaders.
    pub loaders: Vec<String>,
    /// ISO publish timestamp.
    pub date_published: String,
    /// Files included in this version.
    pub files: Vec<ResourceFile>,
}

impl ProjectVersion {
/// Returns the primary file of this version.
/// # Arguments
/// No arguments.
/// # Returns
/// A reference to the primary download file, if present.
/// # Examples
/// ```rust,ignore
/// let _ = value.best_file();
/// ```
    pub fn best_file(&self) -> Option<&ResourceFile> {
        ResourceFile::best_file(&self.files)
    }
}
