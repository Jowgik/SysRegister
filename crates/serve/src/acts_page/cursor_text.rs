//! A cursor as its text.

use super::cursor::Cursor;
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::wire::{self, base64};

/// The cursor as its text holds it, base64 over this JSON.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CursorText {
    wall: String,
    sequence: i64,
}

impl Cursor {
    /// The cursor's text, as `next` answers it.
    pub(super) fn text(&self) -> Result<String, Refusal> {
        let held = CursorText { wall: self.wall.to_string(), sequence: self.sequence };
        Ok(base64(&serde_json::to_vec(&held).map_err(|_unwritten| Refusal::QueryCursorUnread)?))
    }

    /// The cursor a page of `wall` answered as `text`.
    ///
    /// # Errors
    /// `QueryCursorUnread` for a text this route did not give for this wall.
    pub(super) fn read(text: &str, wall: Uuid) -> Result<Self, Refusal> {
        let held: CursorText = serde_json::from_slice(&wire::bytes(text).map_err(|_unread| Refusal::QueryCursorUnread)?).map_err(|_unread| Refusal::QueryCursorUnread)?;
        let named = id::parse(&held.wall).map_err(|_unread| Refusal::QueryCursorUnread)?;
        if named != wall || held.sequence < 1 {
            return Err(Refusal::QueryCursorUnread);
        }
        Ok(Self { wall, sequence: held.sequence })
    }
}
