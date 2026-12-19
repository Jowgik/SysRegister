//! The walls this record founded (design.md section 11; defects row 127): one row for each, its wall's id and its founding act's
//! transaction, written with that act in one database transaction. The walls a restart and the sealer read are the key service's
//! (`keys::KeyService::issued`), each under its own wall; this table is what tells them a wall the record holds and the key service does
//! not list, as when the key database is empty, is another's, or is an older copy. Such a wall is refused by name, never passed over.
//!
//! It is the one table read with no wall set (`store::policy::Reads::WithNoWall`), since a wall nobody lists cannot be asked for by
//! name. A write to it is held to its wall as every table's is. It is derived from the sealed founding act and outside the sealed record:
//! no act is decided from it, and a wall whose row is absent gets it again when it is reopened.

pub mod names;
pub mod row;

pub use names::FoundedColumn;
pub use row::FoundedRow;
