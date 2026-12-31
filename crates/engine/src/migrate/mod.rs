//! The run of a migrator's steps on a database, the record's, the key service's and the secrets' alike: each step's verdict for an
//! earlier build, the column the recorded migration row carries it in, and the one door every migrator passes (`applied`). It knows
//! no step of any of the three: each database's list of steps is its owner's (`schema`, `keys`, `seeds`).

mod admission;
mod applied;
pub mod compat;
mod migrator;
pub mod recorded;
mod recorded_steps;
mod step;
mod verdict_column;

pub(crate) use applied::{alone, applied, locked, ran, shared};
pub use compat::Compat;
pub use migrator::migrator_of;
pub use recorded::Recorded;
