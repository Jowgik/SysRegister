//! State and its hash chain (founder-rulings.md#state and #hash-and-seal): a unit's versions, one per
//! transaction that changed it, written once and never changed. A version is numbered from 1 with no gap, and the next is
//! always the last plus one, checked; no caller chooses a number. Its leaf is `base::leaf`'s one formula over the previous
//! version's leaf (an explicit absence for version 1), the unit, the kind and version it is realized under (version 1 only; a
//! later version commits to them through the leaf before it), the version, the transaction, the time, and every field
//! that changed, so a version's leaf commits to the whole history before it. The engine writes a version in the same
//! database transaction as the rows it covers; a copy of state never differs from what these rows rebuild (SSOT).

pub mod before;
mod chain;
pub mod change;
mod change_fields;
pub mod changes;
mod checked;
pub mod following;
pub mod last;
pub mod opens;
mod sealed_order;
pub mod stored_changes;
pub mod version;
pub mod version_row;
#[cfg(test)]
#[path = "../../tests/doors/state.rs"]
mod doors;

pub use before::Before;
pub use change::Change;
pub use changes::Changes;
pub use last::Last;
pub use opens::Opens;
pub use stored_changes::Stored;
pub use version::Version;
pub use version_row::VersionRow;
