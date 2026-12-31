//! What a pass tells the operator.

use super::came::Came;
use super::sealed::Sealed;
use crate::error_stream::named;
use engine::refusal::Refusal as EngineRefusal;

/// What one pass tells the operator on the error stream: each wall that signed a head, and each wall that did not seal, by its cause. No
/// failure ends the sealer's run: it is told again by each pass that meets it, and the error stream is the one place it is recorded.
pub(super) fn tell(database: &str, passed: &Result<Vec<Sealed>, EngineRefusal>) {
    match passed {
        // Non-fatal: nothing was signed or written, the other database's walls are still sealed, and the next pass lists these again.
        Err(refused) => named(format_args!("sealer: {database}: the walls could not be listed: {refused:?}")),
        Ok(sealed) => {
            for each in sealed {
                match each.came() {
                    Came::Signed(0) => {}
                    Came::Signed(written) => named(format_args!("sealer: {database}: wall {} signed {written} head(s)", each.wall())),
                    // Non-fatal, these three: the head store keeps the wall's last signed head, up to which reads go on (design.md section
                    // 11), the other walls are sealed, and the next pass takes this wall again.
                    Came::Withheld(findings) => named(format_args!("sealer: {database}: wall {} withheld, {findings} finding(s)", each.wall())),
                    Came::Unread(refused) => named(format_args!("sealer: {database}: wall {} unread: {refused:?}", each.wall())),
                    Came::Refused(refused) => named(format_args!("sealer: {database}: wall {} refused: {refused:?} ({})", each.wall(), refused.code())),
                }
            }
        }
    }
}
