//! The keys a fact's value is found, filtered and ordered by in the database (ADR 0004; founder-rulings.md#cell-and-scale, 2026-12-01:
//! "yes. put an agent on it. don't create chokepoints"). A fact's value is stored as bytes (`FactValue::encode`), and Postgres
//! orders bytes as unsigned, so a whole number of 8 big-endian bytes is in order within its non-negatives and within its negatives,
//! the negatives after the non-negatives. Two keys are built from those bytes by typed expressions, the same expression in the
//! statement and in the index, so the index serves the statement:
//!
//! - the bounded key: the bytes of a fact whose type is a time, an amount, a yes or no or a number (at most 8 bytes), and absent
//!   for a fact of any other type, so a long text never enters this index. A page reads the negatives and the others as two
//!   segments (`page::Segment`), each in the order of its bytes;
//! - the equal key: the md5 of the value's bytes, a short key for any value, so a text of a megabyte is found by an index whose
//!   entries stay short; the statement also compares the bytes, so a collision finds nothing wrong.
//!
//! No row is changed and no column is added: the previous engine writes the same rows, and the indexes are built over them. (A cast
//! of the bytes to a whole number is not available: Postgres 17.11 refuses `bytea` to `bigint`, run `keyed_indexes`, 2026-12-01.)

pub mod compared;
mod expressions;
mod lookups;

pub use compared::Key;
