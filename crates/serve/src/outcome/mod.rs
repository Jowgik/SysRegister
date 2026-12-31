//! A transaction's outcome read whole (design.md section 3: an act node holds "trigger, action, transaction, the grants used, the
//! operation and level it entered by"; defects.md row 139): why an act was applied or refused, the kind version it ran under, what it
//! called, the grant it used, the block that seals it, and the records it changed, each read by the transaction.

mod answers;
mod route;

pub use answers::OutcomeAnswer;
