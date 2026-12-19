//! Where a writer takes its times from.

use crate::outcome::Outcome;

/// Where a writer takes its times from. The database's clock is the writer's time, read inside the transaction it commits
/// (Decided 2026-11-13d, founder-rulings.md#the-test: "db time."); a replay gives, in order, the times of the
/// outcomes an engine answered on an earlier record, so a second database can be made to replay the first (core-rules.md,
/// bar 2). An outcome is made only by the engine (its fields are this crate's), so no caller states a time (option D,
/// founder-rulings.md#atoms-and-units: "A unit holds its id and time as private properties set once by the engine").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Clock {
    /// The database's clock, read inside the command's transaction, never before the wall's last time (`Last::admit`).
    System,
    /// The outcomes of an earlier record, one for each act, in order: each gives its transaction's time.
    Replay(Vec<Outcome>),
    /// The database's clock, as `System`, with the attempts timer struck by hand (`Writer::minute`) in place of each minute, so
    /// a test sees the timer write without waiting a minute (Decided 2026-11-15c). Only the engine's own tests build it (the
    /// `hand-clock` feature, crates/engine/Cargo.toml); no other build can name it.
    #[cfg(feature = "hand-clock")]
    Hand,
}
