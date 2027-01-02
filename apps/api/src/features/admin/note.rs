use serde::Deserialize;

const MAX_NOTE_LENGTH: usize = 200;

#[derive(Debug, Default, Deserialize)]
#[serde(try_from = "String")]
pub struct Note(String);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Explanation {
    pub note: Note,
}

impl Note {
    pub fn as_text(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Note {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let note = text.trim();
        if note.chars().count() > MAX_NOTE_LENGTH {
            return Err("the note is too long");
        }
        Ok(Self(note.to_owned()))
    }
}
