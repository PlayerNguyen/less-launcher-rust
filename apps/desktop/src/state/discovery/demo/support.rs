//! Compact constructors for demo resource projects.

use less_discovery::{ResourceProject, ResourceType};

pub(super) const VERSIONS: &[&str] = &["1.20.1", "1.21.1", "1.21.4"];

#[allow(clippy::too_many_arguments)]
/// Builds one demo resource project from compact field arguments.
/// # Arguments
/// * `id` - Resource identifier.
/// * `itle` - Input value.
/// * `author` - Input value.
/// * `description` - Input value.
/// * `categories` - Input value.
/// * `versions` - Input value.
/// * `downloads` - Input value.
/// * `follows` - Input value.
/// * `pdated` - Input value.
/// # Returns
/// A populated `ResourceProject` with demo image URLs.
/// # Examples
/// ```rust,ignore
/// let _ = project(id, itle, author, description, categories, versions, downloads, follows, pdated);
/// ```
pub(super) fn project(
    id: &str,
    title: &str,
    author: &str,
    description: &str,
    categories: &[&str],
    versions: &[&str],
    downloads: u64,
    follows: u64,
    updated: &str,
) -> ResourceProject {
    ResourceProject {
        id: id.into(),
        slug: id.to_lowercase(),
        title: title.into(),
        author: author.into(),
        description: description.into(),
        icon_url: Some(format!("demo://icon/{id}")),
        cover_url: Some(format!("demo://cover/{id}")),
        gallery_urls: vec![
            format!("demo://cover/{id}"),
            format!("demo://cover/{id}-b"),
            format!("demo://cover/{id}-c"),
        ],
        downloads,
        follows,
        categories: categories.iter().map(|value| (*value).to_string()).collect(),
        versions: versions.iter().map(|value| (*value).to_string()).collect(),
        resource_type: ResourceType::Mod,
        date_created: format!("{updated}T00:00:00Z"),
        date_modified: format!("{updated}T12:00:00Z"),
        latest_version: None,
        license: Some("MIT".into()),
    }
}

/// Sets the resource type on a demo project.
/// # Arguments
/// * `project` - Resource project being rendered.
/// * `resource_type` - Selected resource type.
/// # Returns
/// The project with its resource type replaced.
/// # Examples
/// ```rust,ignore
/// let _ = typed(project, resource_type);
/// ```
pub(super) fn typed(mut project: ResourceProject, resource_type: ResourceType) -> ResourceProject {
    project.resource_type = resource_type;
    project
}
