//! What a row type the seal reaches states.

use crate::stored::reach::Reach;
use crate::stored::stored_row::Stored;

/// A row the seal reaches: the one home of its `Reach`. Its `Stored::SEALING` is `Sealing::Reached(Self::REACH)`.
pub trait Reaches: Stored {
    /// How the seal reaches the rows.
    const REACH: Reach<Self::Column>;
}
