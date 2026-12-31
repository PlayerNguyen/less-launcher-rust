use std::cmp::Ordering;
use std::fmt;

use super::{PrereleaseId, Version};

impl Ord for Version {
    /// Compares two semantic versions using numeric core and prerelease precedence.
    ///
    /// # Arguments
    ///
    /// * `other` - Other version to compare with.
    ///
    /// # Returns
    ///
    /// `Ordering::Less`, `Equal` or `Greater` according to semantic version ordering.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let ordering = Version::parse("1.2.0").unwrap().cmp(&Version::parse("1.1.9").unwrap());
    /// assert_eq!(ordering, std::cmp::Ordering::Greater);
    /// ```
    fn cmp(&self, other: &Self) -> Ordering {
        self.major
            .cmp(&other.major)
            .then(self.minor.cmp(&other.minor))
            .then(self.patch.cmp(&other.patch))
            .then_with(
                || match (self.prerelease.is_empty(), other.prerelease.is_empty()) {
                    (true, true) => Ordering::Equal,
                    (true, false) => Ordering::Greater,
                    (false, true) => Ordering::Less,
                    (false, false) => self.prerelease.cmp(&other.prerelease),
                },
            )
    }
}

impl PartialOrd for Version {
    /// Provides total ordering for semantic versions.
    ///
    /// # Arguments
    ///
    /// * `other` - Other version to compare with.
    ///
    /// # Returns
    ///
    /// Always `Some` ordering produced by [`Ord::cmp`].
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let version = Version::parse("1.0.0").unwrap();
    /// assert!(version.partial_cmp(&version).is_some());
    /// ```
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Version {
    /// Formats the version as `MAJOR.MINOR.PATCH` with an optional `-prerelease` suffix.
    ///
    /// # Arguments
    ///
    /// * `formatter` - Destination formatter provided by `std::fmt`.
    ///
    /// # Returns
    ///
    /// `Ok(())` when all components were written, otherwise a formatting error.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use less_update::Version;
    ///
    /// assert_eq!(Version::parse("v1.2.3-rc.1").unwrap().to_string(), "1.2.3-rc.1");
    /// ```
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.prerelease.is_empty() {
            write!(formatter, "-")?;
            for (index, id) in self.prerelease.iter().enumerate() {
                if index > 0 {
                    write!(formatter, ".")?;
                }
                match id {
                    PrereleaseId::Numeric(number) => write!(formatter, "{number}")?,
                    PrereleaseId::Alpha(text) => write!(formatter, "{text}")?,
                }
            }
        }
        Ok(())
    }
}
