//! Who a request is of once its proof holds, and what each such caller asked in the second (ADR 0005 sections 5 and 6; founder,
//! 2026-12-03: "this is severe"). A request is counted for a `Caller` only, and a `Caller` is made in this file alone, by `Front::proved`,
//! from a proof that held against the wall's keys. So counting a request before its proof is proven does not compile, and a request that
//! proves nothing is counted for nobody and leaves nothing behind: not a use of the limit of the key it names, whose owner it would use
//! up, and not an entry for an id it made up. The count holds the second now and the keys proven in it, nothing of an earlier second.

mod counting;
pub mod presented;
pub mod proven;
mod proving;
pub mod second;
pub mod unproved;

pub use presented::Presented;
pub use proven::Caller;
pub use second::Second;
pub use unproved::Unproved;
