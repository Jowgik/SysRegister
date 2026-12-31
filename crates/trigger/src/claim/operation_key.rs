//! The engine's operation identity.
//!
//! One operation is one identity: the origin that asked and the caller's operation key text. It names no trigger id and no
//! framework call id, so the same identity sent again on a retry finds the first outcome even when the retry carries a new
//! trigger id. The signed claim carries it in its custom key field (the wire's `custom`, the tables' `custom_key`), and the
//! record keeps it there; this type is its one owner and its one check.

use super::custom::{CUSTOM_LONGEST, Custom};
use crate::refusal::Refusal;
use base::blank;
use base::id::Uuid;

/// The one check of an operation key's text: 1 to 255 bytes, not blank, holding no NUL. `Custom` and `OperationKey` both call
/// it, so the signed carrier and the typed identity hold the caller's text to the same rule.
///
/// # Errors
/// `CustomKeyLength` when the text is empty or longer than 255 bytes; `CustomKeyBlank` when it is only white space;
/// the abstract unit's `TextHoldsNul` or `TextTooLong` when a text column does not hold it.
pub(super) fn checked(text: &str) -> Result<(), Refusal> {
    if !(1..=usize::from(CUSTOM_LONGEST)).contains(&text.len()) {
        return Err(Refusal::CustomKeyLength);
    }
    if blank::is_blank(text) {
        return Err(Refusal::CustomKeyBlank);
    }
    let _column = base::text::column(text)?;
    Ok(())
}

/// The engine's operation identity: the origin that asked and the caller's stable operation key text. It is independent of
/// the trigger id and of any framework call id: the same identity on a retry finds the first outcome.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OperationKey {
    origin: Uuid,
    text: String,
}

impl OperationKey {
    /// The operation identity of `origin` under the caller's key `text`, held to the one check of an operation key.
    ///
    /// # Errors
    /// `CustomKeyLength`, `CustomKeyBlank` or the abstract unit's text refusal, as `checked` gives them.
    pub fn new(origin: Uuid, text: &str) -> Result<Self, Refusal> {
        checked(text)?;
        Ok(Self { origin, text: text.to_owned() })
    }

    /// The operation identity a claim of `origin` carries in `custom`, or none when the claim names no operation key.
    ///
    /// # Errors
    /// As `new`, for a key text outside its one check.
    pub fn of(origin: Uuid, custom: &Custom) -> Result<Option<Self>, Refusal> {
        match custom {
            Custom::Absent => Ok(None),
            Custom::Key(text) => Self::new(origin, text).map(Some),
        }
    }

    /// The origin whose operation this is.
    #[must_use]
    pub const fn origin(&self) -> Uuid {
        self.origin
    }

    /// The caller's operation key text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

