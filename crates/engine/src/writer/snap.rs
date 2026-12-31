//! What the writer was before a batch was decided.

use super::ticker::Ticker;
use crate::attempts::Attempts;
use crate::sealing::Tips;
use crate::timed::Timed;
use base::time::Last;

/// The state of the writer a batch changes: what it was before the batch was decided.
#[derive(Debug)]
pub struct Snap {
    pub(super) last: Last,
    pub(super) tip: Tips,
    pub(super) ticker: Ticker,
    pub(super) attempts: Attempts,
    pub(super) timed: Timed,
}
