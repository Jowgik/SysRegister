//! Leaf (founder-rulings.md#hash-and-seal): the one hash formula of every unit and of the seal. A leaf is the
//! sha256 of its domain's tag, then each field as its tag and its bytes: fixed width for an id (16), a time or an
//! integer (8, big-endian), a leaf (32) and a flag (1); a length of 4 bytes, big-endian, before text and bytes. No two
//! different lists of fields give the same input, so no two units, and no two rows of one unit, share a leaf unless they
//! are the same. One formula, one home: no unit encodes a hash of its own.

pub mod domain;
pub mod field;
pub mod formula;
pub mod stored;

pub use domain::Domain;
pub use field::Field;
pub use stored::parse;
