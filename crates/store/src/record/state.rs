//! The unit versions table: a unit's versions, one per transaction that changed it, written once.

pub mod names;
mod row;

pub use names::VersionColumn;
