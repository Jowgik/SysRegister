//! How a record of commands is read.

/// How a record of commands is read: whole, where a command or a block with nothing behind it is refused, or only what the wall's
/// chain of blocks seals, where such an act is left out for the audit to name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reading {
    /// Every stored command and every block, each with its rows: an act missing either is refused.
    Whole,
    /// Only the acts the chain seals with their rows behind them.
    Sealed,
}
