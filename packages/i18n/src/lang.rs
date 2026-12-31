#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    Vi,
    En,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::Vi, Lang::En];

    /// Returns the stable language code used in settings.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The lowercase code `vi` or `en`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// assert_eq!(less_i18n::Lang::En.code(), "en");
    /// ```
    pub const fn code(self) -> &'static str {
        match self {
            Lang::Vi => "vi",
            Lang::En => "en",
        }
    }

    /// Native name of the language, shown in the language picker.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The native language name such as `Tiếng Việt` or `English`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// assert_eq!(less_i18n::Lang::Vi.label(), "Tiếng Việt");
    /// ```
    pub const fn label(self) -> &'static str {
        match self {
            Lang::Vi => "Tiếng Việt",
            Lang::En => "English",
        }
    }

    /// Returns the other language in cycling order.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The opposite [`Lang`] variant.
    ///
    /// # Examples
    ///
    /// ```rust
    /// assert_eq!(less_i18n::Lang::Vi.next(), less_i18n::Lang::En);
    /// ```
    pub const fn next(self) -> Lang {
        match self {
            Lang::Vi => Lang::En,
            Lang::En => Lang::Vi,
        }
    }

    /// Parses a persisted language code.
    ///
    /// # Arguments
    ///
    /// * `code` - Persisted language code such as `vi` or `en`.
    ///
    /// # Returns
    ///
    /// The matching [`Lang`], or `None` when the code is unknown.
    ///
    /// # Examples
    ///
    /// ```rust
    /// assert_eq!(less_i18n::Lang::from_code("vi"), Some(less_i18n::Lang::Vi));
    /// ```
    pub const fn from_code(code: &str) -> Option<Lang> {
        match code.as_bytes() {
            b"vi" => Some(Lang::Vi),
            b"en" => Some(Lang::En),
            _ => None,
        }
    }
}
