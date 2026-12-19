//! One pass over every wall.

use super::came::Came;
use super::sealed::Sealed;
use engine::refusal::Refusal as EngineRefusal;
use engine::walls::Walls;
use sealer::held::HeldHeads;
use sealer::signing::{Outcome, Sealer};
use sealer::store::HeadWriter;

/// One pass over every wall `walls` holds: each wall's chain read as stored and sealed, each head not yet signed signed and written to
/// `heads`, in order. A wall that cannot be read or sealed is named with its cause, and the others are sealed. It takes held heads alone:
/// a pass that would ask the store about every wall each time does not compile.
///
/// # Errors
/// As `Walls::stored_chains`: the list of the walls could not be read.
pub async fn pass(walls: &Walls, sealer: &Sealer, heads: &mut HeldHeads<impl HeadWriter>) -> Result<Vec<Sealed>, EngineRefusal> {
    let mut sealed = Vec::new();
    for logged in walls.stored_chains().await? {
        let wall = logged.wall();
        let came = match logged.chain() {
            Err(unread) => Came::Unread(unread),
            Ok(chain) => match sealer.seal_log(chain, heads).await {
                Ok(Outcome::Signed(written)) => Came::Signed(written),
                Ok(Outcome::Withheld(report)) => Came::Withheld(report.findings().len()),
                Err(refused) => Came::Refused(refused),
            },
        };
        sealed.push(Sealed { wall, came });
    }
    Ok(sealed)
}
