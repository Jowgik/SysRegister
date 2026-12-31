//! Several batches of one wall in flight at once (docs/design.md, section 8: "Writers work in parallel, as Postgres does, while
//! every promise holds"; founder, 2026-11-17: "multiple writers replace it. keep the promises", "also, we can't do sequential.
//! postgres does parallel. we must match its spped"). One decider, the wall's writer task, decides every command in order from
//! memory and stages each batch whole in a `Sheet` (the wall's sequence and its seal are made there, in order). A writer task for
//! each of a few connections only sends a sheet it is given. Batches run on the connections at once and commit in the order they
//! were decided in: a batch's `COMMIT` waits for the one before it, so the rows of the wall are always a prefix of its sequence,
//! and a batch that holds a reference to a row an earlier batch in flight writes is not sent before that batch has committed (the
//! database checks a reference against the rows committed). A batch that fails makes every batch after it roll back, since each
//! was decided on the memory the failed one changed; the decider reads the wall's memory again once every batch is finished.

mod connection;
mod delivering;
pub mod done;
pub mod ended;
pub mod failure;
pub mod finished;
pub mod flight;
pub mod in_flight;
pub mod job;
pub mod lead;
pub mod marked;
mod opening;
mod ordered;
pub mod progress;
mod releasing;
mod reports;
mod reserving;
mod run_ending;
mod sending;
mod serving;
pub mod settling;
mod standing;
pub mod turn;
pub mod unwinding;
pub mod waits;
mod waking;
pub mod woken;

pub use done::Done;
pub use ended::Ended;
pub use failure::Failure;
pub use finished::Finished;
pub use flight::Flight;
pub use in_flight::Pipe;
pub use job::Job;
pub use lead::Lead;
pub use marked::Marked;
pub use progress::Progress;
pub use settling::Settling;
pub use turn::Turn;
pub use waits::Waits;
pub use woken::Woken;
