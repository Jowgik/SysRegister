//! The units a refused move names, as the store holds them (design.md 4.7: "the refusal names each one"; founder-rulings.md, 2026-12-28:
//! the first refusal of a move records its blocking units with its outcome, so that its first answer, every retry and a replay give
//! back those stored units). One row for each unit or node that blocks the move, in the order the refusal names them, with what it
//! breaks and so the change it is suggested: written once, in the refused act's own database transaction, and never changed.
//!
//! The rows are sealed in a log of their own (`seal::refusal_log`, `log`): one block for each refusal that names units, written in the same
//! database transaction, chained, signed by the sealer and anchored under the log's id (design.md E5). The act's own block counts nothing
//! of them, so an engine that knows neither table finds the wall's counts, roots and heads as it writes them itself. A refusal recorded
//! before these rows were kept has none, and its answer says so (`outcome::Named::Unrecorded`).

pub mod breaks_bytes;
pub mod log;
pub mod names;
pub mod proving;
pub mod row;
pub mod seal_names;
pub mod seal_row;

pub use breaks_bytes::BreaksCase;
pub use log::{RefusalLog, UnitRows};
pub use names::{RefusalUnitColumn, RefusalUnitConstraint};
pub use proving::RefusedMoves;
pub use row::RefusalUnitRow;
pub use seal_names::{RefusalSealColumn, RefusalSealConstraint};
pub use seal_row::RefusalSealRow;
