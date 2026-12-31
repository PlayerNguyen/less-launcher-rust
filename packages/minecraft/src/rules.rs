//! Evaluation of Mojang `rules` against a [`Platform`].

use crate::types::{Platform, Rule, RuleAction};

impl Rule {
    /// Returns `true` when this rule's OS, arch, version and feature constraints all match.
    ///
    /// # Arguments
    ///
    /// * `platform` - Platform snapshot providing OS, architecture, OS version and feature flags.
    ///
    /// # Returns
    ///
    /// `true` when every constraint present on this rule matches the platform, otherwise `false`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let matched = rule.matches(&platform);
    /// ```
    pub fn matches(&self, platform: &Platform) -> bool {
        if let Some(os) = &self.os {
            if let Some(name) = &os.name
                && name != platform.os.rule_name()
            {
                return false;
            }
            if let Some(arch) = &os.arch
                && arch != platform.arch.rule_name()
            {
                return false;
            }
            if let Some(expected) = &os.version {
                match &platform.os_version {
                    Some(actual) if version_matches(actual, expected) => {}
                    _ => return false,
                }
            }
        }
        if let Some(features) = &self.features {
            for (name, expected) in features {
                if platform.feature(name) != *expected {
                    return false;
                }
            }
        }
        true
    }
}

/// Evaluates a Mojang rule list.
///
/// No rules (`None` or empty) means allowed. With rules, the last matching rule wins and the
/// default is disallowed when no rule matches.
///
/// # Arguments
///
/// * `rules` - Optional slice of rules to evaluate in order.
/// * `platform` - Platform snapshot passed to each rule's [`Rule::matches`] check.
///
/// # Returns
///
/// `true` when the rules allow the item for the platform, otherwise `false`.
///
/// # Examples
///
/// ```rust,ignore
/// let allowed = allows(rules.as_deref(), &platform);
/// ```
pub fn allows(rules: Option<&[Rule]>, platform: &Platform) -> bool {
    let Some(rules) = rules else {
        return true;
    };
    if rules.is_empty() {
        return true;
    }
    let mut allowed = false;
    for rule in rules {
        if rule.matches(platform) {
            allowed = rule.action == RuleAction::Allow;
        }
    }
    allowed
}

/// Matches `actual` against the regex used in Mojang's `os.version` rules (e.g. `^10\\.`).
///
/// Uses the `regex` crate so anchors, alternations and character classes behave like the
/// official launcher. Falls back to a literal prefix check when a pattern is not valid regex.
///
/// # Arguments
///
/// * `actual` - Detected OS version string, such as `"10.15.7"`.
/// * `pattern` - Mojang `os.version` pattern, such as `"^10\\."`.
///
/// # Returns
///
/// `true` when the pattern matches the detected version, otherwise `false`.
///
/// # Examples
///
/// ```rust,ignore
/// assert!(version_matches("10.15.7", "^10\\."));
/// ```
fn version_matches(actual: &str, pattern: &str) -> bool {
    if let Ok(regex) = regex::Regex::new(pattern) {
        return regex.is_match(actual);
    }
    let cleaned = pattern
        .trim_start_matches('^')
        .replace("\\.", ".")
        .trim_end_matches('$')
        .trim_end_matches(".*")
        .to_string();
    actual.starts_with(&cleaned)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::OsRule;

    fn allow_os(name: &str) -> Rule {
        Rule {
            action: RuleAction::Allow,
            os: Some(OsRule {
                name: Some(name.into()),
                ..Default::default()
            }),
            features: None,
        }
    }

    fn disallow_os(name: &str) -> Rule {
        Rule {
            action: RuleAction::Disallow,
            os: Some(OsRule {
                name: Some(name.into()),
                ..Default::default()
            }),
            features: None,
        }
    }

    #[test]
    fn no_rules_allows_everything() {
        assert!(allows(None, &Platform::windows()));
        assert!(allows(Some(&[]), &Platform::linux()));
    }

    #[test]
    fn last_matching_rule_wins() {
        let rules = vec![allow_os("windows"), disallow_os("osx")];
        assert!(allows(Some(&rules), &Platform::windows()));
        assert!(!allows(Some(&rules), &Platform::linux()));
        assert!(!allows(Some(&rules), &Platform::macos()));
    }

    #[test]
    fn feature_rules_match_platform_features() {
        let mut features = std::collections::HashMap::new();
        features.insert("has_custom_resolution".to_string(), true);
        let rule = Rule {
            action: RuleAction::Allow,
            os: None,
            features: Some(features),
        };
        assert!(!rule.matches(&Platform::windows()));
        assert!(rule.matches(&Platform::windows().with_feature("has_custom_resolution", true)));
    }

    #[test]
    fn simple_version_patterns_match() {
        assert!(version_matches("10.15.7", "^10\\."));
        assert!(!version_matches("11.0", "^10\\."));
        assert!(version_matches("11.7.10", "^(10|11)\\."));
        assert!(!version_matches("12.0", "^(10|11)\\."));
    }
}
