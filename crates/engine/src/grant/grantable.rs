//! Every operation a grant node can grant.

use action::operation::Operation;

/// Every operation a grant node can grant, once, in the order of `Operation`'s table: its numbers walked from 1 through the one
/// numbering (`Operation::from_number`, a match with no catch-all arm) until a number names no operation, so no list of the
/// operations is stored and no successor chain is written (ban 19).
pub fn operations() -> impl Iterator<Item = Operation> {
    (1_i64..).map(Operation::from_number).take_while(Result::is_ok).flatten()
}
