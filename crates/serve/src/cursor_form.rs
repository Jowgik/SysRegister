//! The one form a list's cursor has as text: base64 over its JSON.

use contract::refusal::Refusal;
use contract::wire::{self, base64};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// The text of `cursor`, as a page's `next` answers it.
///
/// # Errors
/// `QueryCursorUnread` when it cannot be written.
pub(crate) fn written<C: Serialize>(cursor: &C) -> Result<String, Refusal> {
    Ok(base64(&serde_json::to_vec(cursor).map_err(|_unwritten| Refusal::QueryCursorUnread)?))
}

/// The cursor whose text is `text`; whether it is of the list asked is the list's own to check.
///
/// # Errors
/// `QueryCursorUnread` for a text `written` gives for no cursor of this shape.
pub(crate) fn read<C: DeserializeOwned>(text: &str) -> Result<C, Refusal> {
    serde_json::from_slice(&wire::bytes(text).map_err(|_unread| Refusal::QueryCursorUnread)?).map_err(|_unread| Refusal::QueryCursorUnread)
}
