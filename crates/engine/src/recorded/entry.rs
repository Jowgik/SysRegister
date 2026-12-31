//! What one block of the record seals.

use crate::cause::Cause;
use crate::recorded::row::CommandRow;
use crate::refusal_history::RefusalHistory;
use crate::repeat::RepeatRow;
use base::mark::Read;
use transaction::Header;

/// What one block of the record seals: an act, by its transaction, with its command as stored, or a repeated refusal, by its row,
/// with the first refusal's cause (Decided 2026-11-14b, A and B).
#[derive(Debug, Clone)]
pub enum Entry {
    /// An act, by its transaction, and the command stored with it.
    Act(Header<Cause, Read>, Kept),
    /// A repeated refusal: its row, which holds its command, the cause of the first refusal it repeats, and its typed history.
    Repeat(RepeatRow<Read>, Cause, RefusalHistory),
}

/// The command row stored with an act: kept, or missing, which the determinism check names (`Difference::CommandMissing`).
#[derive(Debug, Clone)]
pub enum Kept {
    /// The command row stored under the act's transaction.
    Row(CommandRow<Read>),
    /// No command is stored under the act's transaction.
    Missing,
}
