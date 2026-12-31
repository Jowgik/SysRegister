//! A cursor as its text.

use super::cursor::Cursor;
use crate::cursor_form;
use base::id::{self, Uuid};
use contract::refusal::Refusal;

/// The cursor as its text holds it (`cursor_form`).
#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CursorText {
    wall: String,
    kind: String,
    unit: String,
}

impl Cursor {
    /// The cursor's text, as `next` answers it.
    pub(super) fn text(&self) -> Result<String, Refusal> {
        cursor_form::written(&CursorText { wall: self.wall.to_string(), kind: self.kind.clone(), unit: self.unit.to_string() })
    }

    /// The cursor a page of `kind` of `wall` answered as `text`.
    ///
    /// # Errors
    /// `QueryCursorUnread` for a text this route did not give for this wall and kind.
    pub(super) fn read(text: &str, wall: Uuid, kind: &str) -> Result<Self, Refusal> {
        let held: CursorText = cursor_form::read(text)?;
        let named = id::parse(&held.wall).map_err(|_unread| Refusal::QueryCursorUnread)?;
        if named != wall || held.kind != kind {
            return Err(Refusal::QueryCursorUnread);
        }
        let unit = id::parse(&held.unit).map_err(|_unread| Refusal::QueryCursorUnread)?;
        Ok(Self { wall, kind: held.kind, unit })
    }
}
