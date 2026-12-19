//! How a transaction of a kind is applied.

use crate::refusal::Refusal;

/// How a transaction of a kind is applied. There is one case: whole. A transaction is never applied in part, so no other case
/// exists to choose (no fallback).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Atomicity {
    /// Applied whole or refused whole.
    Whole,
}

base::numbered!(Atomicity, number, Refusal::BodyMalformed, Whole = 1);
