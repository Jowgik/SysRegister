//! Tip (founder-rulings.md#transaction, "2. W1": one writer per wall; founder-rulings.md#hash-and-seal): where a wall's
//! chain stands, held by the wall's one writer. After each commit the writer asks the tip to seal what the commit wrote;
//! the answer is the new block and the tip after it. The tip is a value, not a place that changes: the same tip and the
//! same leaves always give the same block. A writer resuming takes its tip only from a chain the verifier found intact.

pub mod chain_end;
pub mod last;
pub mod sealing;

pub use chain_end::Tip;
pub use last::Last;
