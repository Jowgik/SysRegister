//! The duplicate rule a membership kind declares.

use crate::refusal::Refusal;

/// Whether two nodes of the kind may hold exactly the same members. Its own choice, beside `Pairs`: a kind declares either, both
/// or neither. A node with no member holds no set, so it is compared with none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Duplicates {
    /// Two nodes may hold the same member set.
    Allowed,
    /// No two nodes hold exactly the same member set.
    Refused,
}

base::numbered!(Duplicates, number, Refusal::BodyMalformed, Allowed = 1, Refused = 2);
