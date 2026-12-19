//! What one block seals.

use base::id::Uuid;

/// What one block seals: an act, by the transaction it made, or a repeated refusal, by its trigger (Decided 2026-11-14b, B: a
/// repeat is "written once, tagged and sealed" and writes no transaction).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Sealed {
    /// An act, by its transaction.
    Act(Uuid),
    /// A repeated refusal, by its trigger.
    Repeat(Uuid),
}
