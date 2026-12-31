//! Is every segment of a ledger, read.

use crate::usage::line::Line;

/// Every segment of a ledger read and parsed once: `None` for a segment whose file does not exist. Made only by `Ledger::fold`; its
/// fields are private, so no program outside the crate builds one.
#[derive(Debug)]
pub struct Segments {
    pub(super) awake: Option<Vec<Line>>,
    pub(super) cpu: Option<Vec<Line>>,
    pub(super) egress: Option<Vec<Line>>,
    pub(super) ingress: Option<Vec<Line>>,
    pub(super) request: Option<Vec<Line>>,
    pub(super) transaction: Option<Vec<Line>>,
    pub(super) head: Option<Vec<Line>>,
    pub(super) answer: Option<Vec<Line>>,
    pub(super) timeouts: Option<Vec<Line>>,
}
