#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountKind {
    Microsoft,
    Offline,
}

impl AccountKind {
    /// Returns the human-readable label for this account kind.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A static display string (`"Microsoft"` or `"Offline"`).
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let label = AccountKind::Offline.label();
    /// ```
    pub const fn label(self) -> &'static str {
        match self {
            AccountKind::Microsoft => "Microsoft",
            AccountKind::Offline => "Offline",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub id: String,
    pub username: String,
    pub kind: AccountKind,
    pub uuid: String,
}

impl Account {
    /// Returns the two-character avatar initials derived from the account username.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A two-character uppercase string computed from the username.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let account = Account::offline(1, "Steve");
    /// assert_eq!(account.initials(), "ST");
    /// ```
    pub fn initials(&self) -> String {
        initials_of(&self.username)
    }

    /// Returns a shortened UUID preview suitable for compact UI labels.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// The first at most 13 characters of the UUID followed by `...`.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let account = Account::offline(1, "Steve");
    /// assert!(account.short_uuid().ends_with("..."));
    /// ```
    pub fn short_uuid(&self) -> String {
        let end = self.uuid.len().min(13);
        format!("{}...", &self.uuid[..end])
    }

    /// Creates a deterministic offline account for the given numeric id and username.
    ///
    /// # Arguments
    ///
    /// * `id` - Numeric offline account id used to generate the id and UUID.
    /// * `username` - Requested display name; blank input falls back to `Player_<id>`.
    ///
    /// # Returns
    ///
    /// A new [`Account`] with kind [`AccountKind::Offline`].
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let account = Account::offline(7, "Steve");
    /// let fallback = Account::offline(7, "   ");
    /// ```
    pub fn offline(id: u32, username: &str) -> Account {
        let name = username.trim();
        let username = if name.is_empty() {
            format!("Player_{id:03}")
        } else {
            name.to_string()
        };
        Account {
            id: format!("acc-offline-{id}"),
            uuid: format!("offline-{id:08}-0000-0000-0000-000000000000"),
            username,
            kind: AccountKind::Offline,
        }
    }
}

/// Builds two-character uppercase initials from the first alphanumeric characters of a name.
///
/// # Arguments
///
/// * `name` - Display name to derive initials from; non-alphanumeric characters are skipped.
///
/// # Returns
///
/// A two-character uppercase string, using `?` when no alphanumeric characters exist.
///
/// # Examples
///
/// ```rust,ignore
/// assert_eq!(initials_of("Steve_VN"), "ST");
/// assert_eq!(initials_of(""), "??");
/// ```
pub fn initials_of(name: &str) -> String {
    let mut chars = name.chars().filter(|c| c.is_alphanumeric());
    let first = chars.next().unwrap_or('?');
    let second = chars.next().unwrap_or(first);
    let mut out = String::new();
    out.extend([first.to_ascii_uppercase(), second.to_ascii_uppercase()]);
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsernameError {
    Empty,
    Length,
    Characters,
}

impl UsernameError {
    /// Returns the localized validation message shown for this username error.
    ///
    /// # Arguments
    ///
    /// No arguments.
    ///
    /// # Returns
    ///
    /// A static user-facing error message string.
    ///
    /// # Examples
    ///
    /// ```rust,ignore
    /// let message = UsernameError::Empty.message();
    /// ```
    pub const fn message(self) -> &'static str {
        match self {
            UsernameError::Empty => "Vui lòng nhập username.",
            UsernameError::Length => "Username phải có từ 3 đến 16 ký tự.",
            UsernameError::Characters => "Username chỉ được gồm chữ cái, chữ số và dấu gạch dưới.",
        }
    }
}

/// Minecraft-style offline username: 3-16 ASCII letters, digits or underscores.
///
/// # Arguments
///
/// * `name` - Candidate username; surrounding whitespace is trimmed before validation.
///
/// # Returns
///
/// `Ok(())` when valid, or a [`UsernameError`] describing the first violated rule.
///
/// # Examples
///
/// ```rust,ignore
/// assert_eq!(validate_username("Steve_VN"), Ok(()));
/// assert_eq!(validate_username("ab"), Err(UsernameError::Length));
/// ```
pub fn validate_username(name: &str) -> Result<(), UsernameError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(UsernameError::Empty);
    }
    let len = name.chars().count();
    if !(3..=16).contains(&len) {
        return Err(UsernameError::Length);
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(UsernameError::Characters);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_use_first_two_alphanumeric_characters() {
        assert_eq!(initials_of("Steve_VN"), "ST");
        assert_eq!(initials_of("alex"), "AL");
        assert_eq!(initials_of(""), "??");
    }

    #[test]
    fn offline_account_falls_back_to_generated_name() {
        let acc = Account::offline(7, "   ");
        assert_eq!(acc.username, "Player_007");
        assert_eq!(acc.kind, AccountKind::Offline);
        assert_eq!(acc.initials(), "PL");
    }

    #[test]
    fn username_validation_accepts_minecraft_style_names() {
        assert_eq!(validate_username("Steve_VN"), Ok(()));
        assert_eq!(validate_username("Miner01"), Ok(()));
        assert_eq!(validate_username("   "), Err(UsernameError::Empty));
        assert_eq!(validate_username("ab"), Err(UsernameError::Length));
        assert_eq!(validate_username("this_name_is_too_long"), Err(UsernameError::Length));
        assert_eq!(validate_username("bad name"), Err(UsernameError::Characters));
        assert_eq!(validate_username("tiếngViệt"), Err(UsernameError::Characters));
    }
}
