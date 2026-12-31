//! The units a failing row touches (design.md section 11, founder-rulings.md#hash-and-seal, "ok. B."): when a row fails its tag
//! or the seal, every unit of the transaction the row belongs to is held out and named, each refused with its own code
//! (`Refusal::UnitHeldOut`) until it is restored; the rest of the wall writes and reads go on. A derived row (a holding, a node's
//! current row, a path of the wall's root) or a repeat that fails its tag holds out what it bears on (its unit, its node, the
//! units its path stands for, the units its command touches), named by the transaction it is stored under or the repeat's
//! trigger; the derived rows are never used as they stand, the memory makes them again from the sealed transactions. The audit reads the whole wall, so it runs whenever the writer reads the
//! wall into its memory (its start, a restore, a batch rolled back), never in a write: a writer never decides from a row the
//! audit has not held to its tag and to the seal.
//!
//! What a failing act touches is read from every source the store keeps of it, its rows and the command it ran (stored whole,
//! design.md section 9), so a row taken out does not take the units it named out of the hold: the units and nodes the act
//! changed or linked, the units its paths move, and the origin keys it began or ended.

pub mod audited;
mod auditing;
mod block_act;
mod command_touches;
pub mod commanded;
pub mod failing;
mod failing_acts;
mod finding_act;
pub mod found;
pub mod held_unit;
pub mod hold;
mod latest;
mod rebuilt_holdings;
mod repeat_touches;
mod scan;
pub mod tags;
pub mod telling;
pub mod told;
mod units_of;
pub mod why;

pub use audited::Audited;
pub use commanded::Commanded;
pub use failing::Failing;
pub use found::Found;
pub use held_unit::HeldUnit;
pub use hold::Hold;
pub use tags::Tags;
pub use told::Told;
pub use why::Why;
