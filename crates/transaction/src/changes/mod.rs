//! What an applied act changes, held as one checked value (founder-rulings.md#transaction, rule 1, "a transaction moves value,
//! changes a fact, changes a membership, or any mix."; #identity-agent-permission, Decided 2026-11-15d, 1, the ceiling of one
//! act; ADR 0002, ADR 0004). `Transaction::applied` takes this value and nothing else of the act's content, so no applied
//! transaction exists whose act is over a ceiling or changes nothing: both are refused here, once, by the one constructor.
//! A transaction read back from the store (`Transaction::stored`, `Transaction::assemble`) is not made through it: its rows
//! were checked when they were written and are held by the leaf and the seal.

pub mod act_changes;
pub mod asked;
pub mod counted;
mod stated;

pub use act_changes::Changes;
pub use asked::Asked;
pub use counted::Counted;
