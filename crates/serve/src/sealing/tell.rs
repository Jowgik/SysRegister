//! What a pass tells the operator.

use super::came::Came;
use super::sealed::Sealed;
use engine::refusal::Refusal as EngineRefusal;

/// What one pass tells the operator on the error stream: each wall that signed a head, and each wall that did not seal, by its cause.
pub(super) fn tell(database: &str, passed: &Result<Vec<Sealed>, EngineRefusal>) {
    match passed {
        Err(refused) => eprintln!("sealer: {database}: the walls could not be listed: {refused:?}"),
        Ok(sealed) => {
            for each in sealed {
                match each.came() {
                    Came::Signed(0) => {}
                    Came::Signed(written) => eprintln!("sealer: {database}: wall {} signed {written} head(s)", each.wall()),
                    Came::Withheld(findings) => eprintln!("sealer: {database}: wall {} withheld, {findings} finding(s)", each.wall()),
                    Came::Unread(refused) => eprintln!("sealer: {database}: wall {} unread: {refused:?}", each.wall()),
                    Came::Refused(refused) => eprintln!("sealer: {database}: wall {} refused: {refused:?} ({})", each.wall(), refused.code()),
                }
            }
        }
    }
}
