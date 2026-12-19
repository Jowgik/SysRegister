//! Where the rows of a write set are put.

use crate::stored::lends::Lends;
use base::refusal::Refusal;

/// Where the rows a unit's write set lists are put, each by its own type, so a sink that holds typed rows is never made to read a
/// statement's text back: a write set is listed once (`store::trigger::rows_into`, `store::node::rows_into`,
/// `store::action::act::head_into`) and the one who writes it chooses what it does with each row.
pub trait Sink {
    /// The refusal the sink gives: it holds the unit's own.
    type Refusal: From<Refusal>;

    /// Take one row.
    ///
    /// # Errors
    /// The sink's refusal of the row.
    fn put<S: Lends>(&mut self, row: &S) -> Result<(), Self::Refusal>;
}
