//! Maven coordinate parsing and repository path generation for Minecraft libraries.

use std::fmt;
use std::str::FromStr;

use less_error::{Error, Result};
pub use crate::types::MavenCoordinate;

impl MavenCoordinate {
    /// Parses `group:artifact:version[:classifier][@extension]`.
    ///
    /// Returns [`Error::InvalidInput`] when the string has fewer than 3 or more than 4
    /// colon-separated non-empty parts.
    ///
    /// # Arguments
    ///
    /// * `value` - Maven coordinate string such as `org.lwjgl:lwjgl:3.3.3:natives-windows`.
    ///
    /// # Returns
    ///
    /// The parsed [`MavenCoordinate`] or [`Error::InvalidInput`] for malformed input.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let coord = MavenCoordinate::parse("com.example:lib:1.0@zip")?;
    /// ```
    pub fn parse(value: &str) -> Result<Self> {
        let (coords, extension) = match value.split_once('@') {
            Some((coords, ext)) => (coords, ext.to_string()),
            None => (value, "jar".to_string()),
        };
        let parts: Vec<&str> = coords.split(':').collect();
        if parts.len() < 3 || parts.len() > 4 || parts.iter().any(|p| p.is_empty()) {
            return Err(Error::InvalidInput(format!("maven coordinate: {value}")));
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
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The relative repository path for this coordinate, including classifier and extension.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let path = coord.path();
    /// ```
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

    /// Parses a Maven coordinate string into a [`MavenCoordinate`].
    ///
    /// # Arguments
    ///
    /// * `s` - Maven coordinate string in `group:artifact:version[:classifier][@extension]` form.
    ///
    /// # Returns
    ///
    /// The parsed [`MavenCoordinate`], or [`Error::InvalidInput`] when the format is invalid.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let coord: MavenCoordinate = "org.lwjgl:lwjgl:3.3.3".parse()?;
    /// ```
    fn from_str(s: &str) -> Result<Self> {
        Self::parse(s)
    }
}

impl fmt::Display for MavenCoordinate {
    /// Formats the coordinate as `group:artifact:version[:classifier][@extension]`.
    ///
    /// # Arguments
    ///
    /// * `f` - Destination formatter that receives the Maven coordinate text.
    ///
    /// # Returns
    ///
    /// `Ok(())` when formatting succeeds, or a formatter error if writing fails.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let text = format!("{coord}");
    /// ```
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
        assert!(matches!(MavenCoordinate::parse("bad"), Err(Error::InvalidInput(_))));
        assert!(matches!(MavenCoordinate::parse("a:b:c:d:e"), Err(Error::InvalidInput(_))));
    }
}
