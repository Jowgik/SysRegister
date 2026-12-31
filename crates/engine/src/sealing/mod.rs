//! The seal in the writer (founder-rulings.md#hash-and-seal: "I want to create an unbroken chain
//! of hashes, similar to blockchain"; founder-rulings.md#transaction, "2. W1": one writer per wall). The wall's one writer
//! holds the `seal::tip::Tip`. Each command it commits writes the leaves of its rows per table (`seal::written::Written`:
//! the trigger, the transaction, every version of a unit the commit made, the act's action and memberships, and its node),
//! the tip seals them into the next block
//! (`Tip::seal`), and the block's rows are inserted through the store in the same database transaction as the command, so a
//! command that fails writes no block and a block never stands without its commit. A writer opening a wall reads the wall's
//! blocks as a `seal::verify::Chain`, asks the seal whether it is intact (`Chain::intact`), and takes its tip only from the
//! `Intact` the seal gives back (`Tip::after`): a chain that is not intact is refused (`ChainNotIntact`), never resumed.
//!
//! Verifying (`verify`) reads every block (`Blocks`) and the rows of the wall (`Rows`), recomputes the leaves the rows give
//! by the units' own functions, and hands both to `Chain::verify` with what the wall has published (`Publication`); the typed
//! `Report` it returns names each tampering as a `Finding`. The commit a transaction belongs to is the number of the block
//! that names it; a transaction no block names has no number the verifier can prove, so it is named not sealed by its id,
//! beside the removed block or cut tail the chain shows.
//!
//! A row is observed as what its fields recompute to (`Recomputed`): the leaf they give, and whether the row states another,
//! which the seal names changed. A row whose fields the unit's own function refuses gives no leaf; the seal names its table
//! refused, with the code of the engine's typed `Refusal`. A later version whose version before it was removed gives no
//! leaf either; the seal names its table unverifiable. No leaf is made up for a row, and no stated leaf is taken for one.

// Declared first: `hung_rows` makes the macros `each_covered!` and `each_uncovered!`, which `batch`, `hung_tables` and `load` call.
#[macro_use]
mod hung_rows;

mod atoms;
pub mod audit;
pub mod batch;
pub mod batched;
pub mod block;
pub mod block_names;
mod block_repeat;
pub mod blocks;
mod blocks_load;
pub mod changes;
pub mod changes_apply;
mod changes_of;
pub mod commit;
mod cover;
mod covered;
pub mod covering;
mod defines;
pub mod derived;
mod grouped;
mod hangs;
pub mod held;
pub mod holding_check;
mod holdings;
mod holdings_agree;
mod hung_keys;
mod hung_tables;
mod load;
pub mod lost;
pub mod observation;
mod observed;
mod ordered;
pub mod orphans;
pub mod publications;
pub mod putting;
pub mod reach;
mod reach_rows;
pub mod reached;
pub mod recomputed;
pub mod recomputes;
mod refusals_proven;
mod refused;
mod repeats_unsealed;
mod resume;
mod root_paths;
pub mod rows;
mod runs;
pub mod sealed;
mod select;
mod settle;
mod stored_blocks;
mod tell;
pub mod tips;
mod verify;
mod versions;
mod walked;

pub use batched::Batched;
pub use block::BlockRow;
pub use block_names::{BlockColumn, BlockConstraint};
pub use blocks::Blocks;
pub use changes::Changes;
pub use changes_apply::Applied;
pub use commit::Commit;
pub use covering::Covering;
pub use derived::Derived;
pub(crate) use hangs::Hangs;
pub use holding_check::HoldingCheck;
pub use lost::{Carried, Lost};
pub use observation::{Observation, Remade};
pub use orphans::Claimed;
pub use publications::Publications;
pub use putting::{Hung, Sealing};
pub use reach::Reach;
pub use reached::Reached;
pub use recomputed::Recomputed;
pub use recomputes::Recomputes;
pub use rows::Rows;
pub use sealed::Sealed;
pub use tips::Tips;
