//! Gives the leaf a row's tag is made over.

use crate::stored::insert::Insert;
use crate::stored::stored_row::Stored;
use base::refusal::Refusal;

/// The leaf a row's tag is made over (design.md E4), a method of every stored row.
pub trait Tagged: Stored {
    /// The leaf a row's tag is made over: the text of the row's own insert and its values, the tag's slot left out. A row of
    /// either mark has it, so a read row's tag is checked over the leaf its lent row was tagged over; no statement is given back,
    /// so a read row is never written by it.
    ///
    /// # Errors
    /// As `Lends::insert`; the tag's refusal of a value.
    fn tag_leaf(&self) -> Result<[u8; 32], Refusal> {
        let insert = Insert::of(std::slice::from_ref(self))?;
        let [(_at, leaf)] = insert.slots() else {
            return Err(Refusal::StatementMismatch);
        };
        Ok(*leaf)
    }
}

impl<S: Stored> Tagged for S {}
