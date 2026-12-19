//! A product's delete as the route answers it.

use super::delete_bodies::DeleteAnswer;
use base::id::Uuid;
use contract::state;

impl DeleteAnswer {
    /// The answer of the delete of `product`, which the record holds closed.
    pub(crate) fn closed(product: Uuid) -> Self {
        Self { product: product.to_string(), state: String::from(state::State::Closed.text()) }
    }
}
