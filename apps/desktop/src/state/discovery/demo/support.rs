//! Compact constructors for demo resource projects.

use less_discovery::{ResourceProject, ResourceType};

pub(super) const VERSIONS: &[&str] = &["1.20.1", "1.21.1", "1.21.4"];

#[allow(clippy::too_many_arguments)]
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

pub(super) fn typed(mut project: ResourceProject, resource_type: ResourceType) -> ResourceProject {
    project.resource_type = resource_type;
    project
}
