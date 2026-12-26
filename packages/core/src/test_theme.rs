use super::*;

#[test]
fn default_theme_is_oled() {
    assert_eq!(ThemeId::default(), ThemeId::Oled);
}

#[test]
fn codes_roundtrip_for_all_themes() {
    for theme in ThemeId::ALL {
        assert_eq!(ThemeId::from_code(theme.code()), Some(theme));
    }
    assert_eq!(ThemeId::from_code("unknown"), None);
}

#[test]
fn serde_uses_lowercase_codes() {
    for theme in ThemeId::ALL {
        let encoded = serde_json::to_string(&theme).unwrap();
        assert_eq!(encoded, format!("\"{}\"", theme.code()));
        let decoded: ThemeId = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, theme);
    }
}
