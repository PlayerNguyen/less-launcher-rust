//! Maven coordinate parsing and repository path generation for Minecraft libraries.

use std::fmt;
use std::str::FromStr;

use crate::error::{Error, Result};

/// Maven coordinates as used by Minecraft libraries:
/// `group:artifact:version[:classifier][@extension]`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MavenCoordinate {
    /// Maven group id (e.g. `org.lwjgl`).
    pub group: String,
    /// Maven artifact id (e.g. `lwjgl`).
    pub artifact: String,
    /// Maven version (e.g. `3.3.3`).
    pub version: String,
    /// Optional classifier (e.g. `natives-windows`).
    pub classifier: Option<String>,
    /// File extension, default `jar`.
    pub extension: String,
}

impl MavenCoordinate {
    /// Parses `group:artifact:version[:classifier][@extension]`.
    ///
    /// Returns [`Error::InvalidCoordinate`] when the string has fewer than 3 or more than 4
    /// colon-separated non-empty parts.
    pub fn parse(value: &str) -> Result<Self> {
        let (coords, extension) = match value.split_once('@') {
            Some((coords, ext)) => (coords, ext.to_string()),
            None => (value, "jar".to_string()),
        };
        let parts: Vec<&str> = coords.split(':').collect();
        if parts.len() < 3 || parts.len() > 4 || parts.iter().any(|p| p.is_empty()) {
            return Err(Error::InvalidCoordinate(value.to_string()));
        }
        Ok(MavenCoordinate {
            group: parts[0].to_string(),
            artifact: parts[1].to_string(),
            version: parts[2].to_string(),
            classifier: parts.get(3).map(|s| (*s).to_string()),
            extension,
        })
    }

    /// Relative path under a Maven repository / `libraries/` directory, e.g.
    /// `org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows.jar`.
    pub fn path(&self) -> String {
        let group_path = self.group.replace('.', "/");
        let file = match &self.classifier {
            Some(classifier) => format!("{}-{}-{}.{}", self.artifact, self.version, classifier, self.extension),
            None => format!("{}-{}.{}", self.artifact, self.version, self.extension),
        };
        format!("{group_path}/{}/{}/{file}", self.artifact, self.version)
    }
}

impl FromStr for MavenCoordinate {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        Self::parse(s)
    }
}

impl fmt::Display for MavenCoordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}", self.group, self.artifact, self.version)?;
        if let Some(classifier) = &self.classifier {
            write!(f, ":{classifier}")?;
        }
        if self.extension != "jar" {
            write!(f, "@{}", self.extension)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_builds_maven_paths() {
        let coord = MavenCoordinate::parse("org.lwjgl:lwjgl:3.3.3:natives-windows").unwrap();
        assert_eq!(coord.group, "org.lwjgl");
        assert_eq!(coord.classifier.as_deref(), Some("natives-windows"));
        assert_eq!(
            coord.path(),
            "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows.jar"
        );
        assert_eq!(MavenCoordinate::parse("com.example:lib:1.0@zip").unwrap().path(), "com/example/lib/1.0/lib-1.0.zip");
    }

    #[test]
    fn rejects_invalid_coordinates() {
        assert!(matches!(MavenCoordinate::parse("bad"), Err(Error::InvalidCoordinate(_))));
        assert!(matches!(MavenCoordinate::parse("a:b:c:d:e"), Err(Error::InvalidCoordinate(_))));
    }
}
