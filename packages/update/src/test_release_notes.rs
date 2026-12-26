use super::*;

fn notes(version: &str, areas: &[(&str, &[&str])]) -> ReleaseNotes {
    ReleaseNotes {
        version: version.to_string(),
        areas: areas
            .iter()
            .map(|(title, items)| ReleaseArea {
                title: (*title).to_string(),
                items: items.iter().map(|item| (*item).to_string()).collect(),
            })
            .collect(),
    }
}

#[test]
fn parses_release_notes_json() {
    let json = r#"{
        "version": "0.2.0",
        "areas": [
            { "title": "Instances", "items": ["Edit instances", "Delete instances"] },
            { "title": "Launcher Updates", "items": ["Check for updates"] }
        ]
    }"#;
    let parsed = ReleaseNotes::parse(json).unwrap();
    assert_eq!(parsed.version, "0.2.0");
    assert_eq!(parsed.areas.len(), 2);
    assert_eq!(
        parsed.areas[0].items,
        vec!["Edit instances", "Delete instances"]
    );
    assert_eq!(parsed.item_count(), 3);
}

#[test]
fn rejects_malformed_or_empty_release_notes() {
    assert!(ReleaseNotes::parse("{").is_err());
    assert!(
        ReleaseNotes::parse(r#"{"version":"","areas":[]}"#)
            .unwrap_err()
            .to_string()
            .contains("version")
    );
    assert!(
        ReleaseNotes::parse(r#"{"version":"0.2.0","areas":[{"title":" ","items":["x"]}]}"#)
            .unwrap_err()
            .to_string()
            .contains("title")
    );
    assert!(
        ReleaseNotes::parse(r#"{"version":"0.2.0","areas":[{"title":"A","items":[" "]}]}"#)
            .unwrap_err()
            .to_string()
            .contains("empty item")
    );
}

#[test]
fn merges_areas_case_insensitively_and_dedupes_items() {
    let merged = merge_release_notes(
        "0.3.0",
        &[
            notes(
                "0.2.0",
                &[
                    ("Launcher", &["Check updates", "Shared"]),
                    ("Instances", &["First"]),
                ],
            ),
            notes(
                "0.3.0",
                &[
                    ("instances", &["Shared", "Second"]),
                    ("java", &["Detect Java"]),
                ],
            ),
        ],
    );
    assert_eq!(merged.version, "0.3.0");
    let titles: Vec<&str> = merged
        .areas
        .iter()
        .map(|area| area.title.as_str())
        .collect();
    assert_eq!(titles, vec!["Instances", "java", "Launcher"]);
    assert_eq!(
        merged.areas[0].items,
        vec![
            "First".to_string(),
            "Shared".to_string(),
            "Second".to_string()
        ]
    );
}

#[test]
fn aggregates_notes_between_current_and_latest_versions() {
    let current = Version::parse("0.1.0").unwrap();
    let latest = Version::parse("0.3.0").unwrap();
    let entries = vec![
        (
            Version::parse("0.3.0").unwrap(),
            notes("0.3.0", &[("Instances", &["Third"])]),
        ),
        (
            Version::parse("0.0.9").unwrap(),
            notes("0.0.9", &[("Old", &["Too old"])]),
        ),
        (
            Version::parse("0.2.0").unwrap(),
            notes("0.2.0", &[("Launcher", &["Second"])]),
        ),
        (
            Version::parse("0.4.0").unwrap(),
            notes("0.4.0", &[("Future", &["Too new"])]),
        ),
        (
            Version::parse("0.1.1").unwrap(),
            notes("0.1.1", &[("Instances", &["First"])]),
        ),
    ];
    let aggregated = aggregate_notes(&current, &latest, &entries);
    assert_eq!(aggregated.version, "0.3.0");
    let titles: Vec<&str> = aggregated
        .areas
        .iter()
        .map(|area| area.title.as_str())
        .collect();
    assert_eq!(titles, vec!["Instances", "Launcher"]);
    assert_eq!(
        aggregated.areas[0].items,
        vec!["First".to_string(), "Third".to_string()]
    );
    assert_eq!(aggregated.areas[1].items, vec!["Second".to_string()]);
}

#[test]
fn aggregation_excludes_current_release_notes() {
    let current = Version::parse("0.2.0").unwrap();
    let entries = vec![(
        current.clone(),
        notes("0.2.0", &[("Old", &["Already shown"])]),
    )];
    let aggregated = aggregate_notes(&current, &Version::parse("0.2.1").unwrap(), &entries);
    assert!(aggregated.areas.is_empty());
    assert_eq!(aggregated.version, "0.2.1");
}
