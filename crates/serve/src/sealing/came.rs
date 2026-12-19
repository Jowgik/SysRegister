//! What one pass came to for one wall.

use engine::refusal::Refusal as EngineRefusal;
use seal::refusal::Refusal as SealRefusal;

/// What one pass came to for one wall.
#[derive(Debug)]
pub enum Came {
    /// The wall's chain holds together: this many heads were signed and written, none when every block was signed before.
    Signed(usize),
    /// The chain does not hold together against the head signed last: nothing was signed, and the report holds this many findings.
    Withheld(usize),
    /// The wall's blocks could not be read.
    Unread(EngineRefusal),
    /// The sealer or the head store refused.
    Refused(SealRefusal),
}
