//! A proof that did not hold.

use contract::refusal::Refusal;

/// A proof that did not hold, as its request is answered.
#[derive(Debug)]
pub enum Unproved {
    /// The request is refused as it stands: the wall is unknown, the claim names another wall or is outside its window, or the proof could
    /// not be read.
    Refused(Refusal),
    /// No key of the wall proves the claim: a signed command answers it as the writer does, an unproven outcome, and every other request as
    /// a refusal.
    Unproven(trigger::refusal::Refusal),
}
