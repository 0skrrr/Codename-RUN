use crate::shared::api_error::ApiError;
use codename_run_api_contract::{ErrorCode, MAX_NAME_CHARACTERS, MIN_NAME_CHARACTERS};

const ALLOWED_SEPARATORS: [char; 4] = [' ', '_', '-', '.'];

#[derive(Debug, PartialEq, Eq)]
pub struct PlayerName {
    pub shown: String,
    pub key: String,
}

impl PlayerName {
    pub fn parse(text: &str) -> Result<Self, ApiError> {
        let shown = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let has_good_length =
            (MIN_NAME_CHARACTERS..=MAX_NAME_CHARACTERS).contains(&shown.chars().count());
        let is_allowed = |c: char| c.is_alphanumeric() || ALLOWED_SEPARATORS.contains(&c);
        let has_letter = shown.chars().any(char::is_alphabetic);
        if !has_good_length || !has_letter || !shown.chars().all(is_allowed) {
            return Err(ApiError(ErrorCode::InvalidName));
        }
        let key = shown.to_lowercase();
        Ok(Self { shown, key })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_names_in_any_language() {
        for name in ["Aneta", "Žofie Nováková", "run_42", "Bob"] {
            assert_eq!(PlayerName::parse(name).unwrap().shown, name);
        }
    }

    #[test]
    fn names_that_look_the_same_share_a_key() {
        let first = PlayerName::parse("  Žofie   N ").unwrap();
        let second = PlayerName::parse("žofie n").unwrap();

        assert_eq!(first.key, second.key);
        assert_eq!(first.shown, "Žofie N");
    }

    #[test]
    fn refuses_other_names() {
        for name in [
            "",
            "ab",
            "   a   ",
            "12345",
            "<b>run</b>",
            &"a".repeat(21),
            "a\u{202e}bc",
        ] {
            assert!(PlayerName::parse(name).is_err(), "{name}");
        }
    }
}
