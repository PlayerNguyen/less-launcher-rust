//! Sort orders supported by resource search.

/// Ordering applied to Discovery results.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ResourceSort {
    /// Best match for the search text.
    #[default]
    Relevance,
    /// Most downloaded resources first.
    Downloads,
    /// Most recently published resources first.
    DatePublished,
    /// Most recently updated resources first.
    DateUpdated,
}

impl ResourceSort {
    /// All sort options in picker order.
    pub const ALL: [ResourceSort; 4] = [
        ResourceSort::Relevance,
        ResourceSort::Downloads,
        ResourceSort::DatePublished,
        ResourceSort::DateUpdated,
    ];

/// Returns the stable sort order code used in select options.
/// # Arguments
/// No arguments.
/// # Returns
/// A lowercase sort code.
/// # Examples
/// ```rust,ignore
/// let _ = code();
/// ```
    pub const fn code(self) -> &'static str {
        match self {
            ResourceSort::Relevance => "relevance",
            ResourceSort::Downloads => "downloads",
            ResourceSort::DatePublished => "published",
            ResourceSort::DateUpdated => "updated",
        }
    }

/// Maps this sort order to the Modrinth API index parameter.
/// # Arguments
/// No arguments.
/// # Returns
/// The Modrinth index value such as `newest` or `updated`.
/// # Examples
/// ```rust,ignore
/// let _ = modrinth_index();
/// ```
    pub const fn modrinth_index(self) -> &'static str {
        match self {
            ResourceSort::Relevance => "relevance",
            ResourceSort::Downloads => "downloads",
            ResourceSort::DatePublished => "newest",
            ResourceSort::DateUpdated => "updated",
        }
    }

/// Parses a sort order code.
/// # Arguments
/// * `code` - Input value.
/// # Returns
/// The matching sort order, or `None` for unknown codes.
/// # Examples
/// ```rust,ignore
/// let _ = from_code(code);
/// ```
    pub fn from_code(code: &str) -> Option<ResourceSort> {
        match code {
            "relevance" => Some(ResourceSort::Relevance),
            "downloads" => Some(ResourceSort::Downloads),
            "published" => Some(ResourceSort::DatePublished),
            "updated" => Some(ResourceSort::DateUpdated),
            _ => None,
        }
    }
}
