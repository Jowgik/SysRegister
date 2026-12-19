//! What a value compares as.

use serde::{Deserialize, Serialize};

/// What a value compares as: whole numbers (time, amount, number), a flag or text, each ordered by its own type.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Scalar {
    Whole(i64),
    Flag(bool),
    Words(String),
}
