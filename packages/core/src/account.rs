#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountKind {
    Microsoft,
    Offline,
}

impl AccountKind {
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
    /// Minecraft services access token for persisted Microsoft accounts.
    pub access_token: String,
    /// Microsoft OAuth refresh token for persisted Microsoft accounts.
    pub refresh_token: String,
    /// Xbox user id, when known.
    pub xuid: String,
    /// OAuth client id used to obtain the persisted tokens.
    pub client_id: String,
    /// Unix timestamp (seconds) when the Minecraft access token expires; `0` if unknown.
    pub token_expires_at: u64,
}

impl Account {
    pub fn initials(&self) -> String {
        initials_of(&self.username)
    }

    pub fn short_uuid(&self) -> String {
        let end = self.uuid.len().min(13);
        format!("{}...", &self.uuid[..end])
    }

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
            access_token: String::new(),
            refresh_token: String::new(),
            xuid: String::new(),
            client_id: String::new(),
            token_expires_at: 0,
        }
    }
}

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
    pub const fn message(self) -> &'static str {
        match self {
            UsernameError::Empty => "Vui lòng nhập username.",
            UsernameError::Length => "Username phải có từ 3 đến 16 ký tự.",
            UsernameError::Characters => "Username chỉ được gồm chữ cái, chữ số và dấu gạch dưới.",
        }
    }
}

/// Minecraft-style offline username: 3-16 ASCII letters, digits or underscores.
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
