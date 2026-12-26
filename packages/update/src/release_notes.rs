//! Parsing and aggregation of the `release-notes.json` release asset.

use std::collections::{HashMap, HashSet};

use less_error::{Error, Result};
use serde::{Deserialize, Serialize};

use crate::version::Version;

/// One business area section of release notes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseArea {
    /// Business area heading.
    pub title: String,
    /// Release note lines inside this area.
    pub items: Vec<String>,
}

/// Structured release notes for one release.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseNotes {
    /// Core version without the leading `v`.
    pub version: String,
    /// Business areas with their note lines.
    pub areas: Vec<ReleaseArea>,
}

impl ReleaseNotes {
    /// Parses and validates a `release-notes.json` document.
    pub fn parse(json: &str) -> Result<Self> {
        let notes: Self = serde_json::from_str(json)?;
        notes.validate()?;
        Ok(notes)
    }

    /// Rejects empty versions, empty area titles and empty note lines.
    pub fn validate(&self) -> Result<()> {
        if self.version.trim().is_empty() {
            return Err(Error::InvalidInput("release notes version is empty".into()));
        }
        for area in &self.areas {
            if area.title.trim().is_empty() {
                return Err(Error::InvalidInput(
                    "release notes area title is empty".into(),
                ));
            }
            if area.items.iter().any(|item| item.trim().is_empty()) {
                return Err(Error::InvalidInput(format!(
                    "release notes area {:?} has an empty item",
                    area.title
                )));
            }
        }
        Ok(())
    }

    /// Total number of note lines across every area.
    pub fn item_count(&self) -> usize {
        self.areas.iter().map(|area| area.items.len()).sum()
    }
}

/// Merges notes from one or more releases into a single document for `version`.
///
/// Areas are matched case-insensitively, duplicate note lines are removed, and areas are sorted
/// alphabetically while items keep their original order.
pub fn merge_release_notes(version: impl Into<String>, notes: &[ReleaseNotes]) -> ReleaseNotes {
    let mut areas: Vec<ReleaseArea> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut seen: HashMap<String, HashSet<String>> = HashMap::new();

    for document in notes {
        for area in &document.areas {
            let key = area.title.to_lowercase();
            let position = match index.get(&key) {
                Some(position) => *position,
                None => {
                    let position = areas.len();
                    index.insert(key.clone(), position);
                    areas.push(ReleaseArea {
                        title: area.title.clone(),
                        items: Vec::new(),
                    });
                    seen.insert(key.clone(), HashSet::new());
                    position
                }
            };
            let items_seen = seen.get_mut(&key).expect("area seen-set exists");
            for item in &area.items {
                let normalized = item.trim();
                if !normalized.is_empty() && items_seen.insert(normalized.to_string()) {
                    areas[position].items.push(normalized.to_string());
                }
            }
        }
    }

    areas.retain(|area| !area.items.is_empty());
    areas.sort_by(|left, right| {
        left.title
            .to_lowercase()
            .cmp(&right.title.to_lowercase())
            .then_with(|| left.title.cmp(&right.title))
    });
    ReleaseNotes {
        version: version.into(),
        areas,
    }
}

/// Aggregates notes for releases in `(current, latest]` in ascending version order.
pub fn aggregate_notes(
    current: &Version,
    latest: &Version,
    entries: &[(Version, ReleaseNotes)],
) -> ReleaseNotes {
    let mut ordered: Vec<(&Version, &ReleaseNotes)> = entries
        .iter()
        .filter(|(version, _)| version > current && version <= latest)
        .map(|(version, notes)| (version, notes))
        .collect();
    ordered.sort_by(|left, right| left.0.cmp(right.0));
    let documents: Vec<ReleaseNotes> = ordered
        .into_iter()
        .map(|(_, notes)| notes.clone())
        .collect();
    merge_release_notes(latest.to_string(), &documents)
}

#[cfg(test)]
#[path = "test_release_notes.rs"]
mod tests;
