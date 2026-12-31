//! The ids a key and its claims name on one wall (design.md 4.2, E1), each by its own name: the one answer to the trigger unit's
//! `KeyNamed` and `Named` asks for the front's parsers, the platform wall's operator and the `jowgik` command alike, so no caller
//! writes its own match from a name to an id.

pub mod key_ids;
mod signer;
pub mod signing_place;

pub use key_ids::KeyIds;
pub use signing_place::Place;
