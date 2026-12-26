use std::cmp::Ordering;
use std::fmt;

use super::{PrereleaseId, Version};

impl Ord for Version {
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
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Version {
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
