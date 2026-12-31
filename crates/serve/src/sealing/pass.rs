//! One pass over every wall.

use super::came::Came;
use super::sealed::Sealed;
use engine::refusal::Refusal as EngineRefusal;
use engine::walls::Walls;
use seal::tip::Last;
use seal::verify::Chain;
use sealer::held::HeldHeads;
use sealer::signing::{Outcome, SigningKey, seal_log};
use sealer::store::HeadWriter;

/// One pass over every wall `walls` holds: each wall's chain read as stored and sealed, each head not yet signed signed and written to
/// `heads`, in order. A wall that cannot be read or sealed is named with its cause, and the others are sealed. It takes held heads alone:
/// a pass that would ask the store about every wall each time does not compile.
///
/// # Errors
/// As `Walls::stored_chains`: the list of the walls could not be read.
pub async fn pass(walls: &Walls, sealer: &SigningKey, heads: &mut HeldHeads<impl HeadWriter>) -> Result<Vec<Sealed>, EngineRefusal> {
    let mut passed = Vec::new();
    for logged in walls.stored_chains().await? {
        let wall = logged.wall();
        let came = match logged.chain() {
            Err(unread) => Came::Unread(unread),
            Ok(chain) => sealed(sealer, chain, heads).await,
        };
        passed.push(Sealed { wall, came });
    }
    Ok(passed)
}

/// One pass over the log of refusal units of every wall `walls` holds (`Walls::stored_refusal_logs`), sealed as `pass` seals the blocks,
/// each head under its log's own id. Most walls have no such log, and a log with no block that `heads` holds no head of asks the store
/// nothing. One emptied after its head was held is withheld here; one emptied before is named by the wall's verification and refuses the
/// wall's writer its start, both of which read the store.
///
/// # Errors
/// As `Walls::stored_refusal_logs`: the list of the walls could not be read.
pub async fn pass_refusals(walls: &Walls, sealer: &SigningKey, heads: &mut HeldHeads<impl HeadWriter>) -> Result<Vec<Sealed>, EngineRefusal> {
    let mut passed = Vec::new();
    for logged in walls.stored_refusal_logs().await? {
        let wall = logged.wall();
        let came = match logged.chain() {
            Err(unread) => Came::Unread(unread),
            Ok(chain) => {
                let held = heads.holds(chain.wall()).await;
                if held || chain.last() != Last::Nothing { sealed(sealer, chain, heads).await } else { Came::Signed(0) }
            }
        };
        passed.push(Sealed { wall, came });
    }
    Ok(passed)
}

/// What sealing `chain` came to.
async fn sealed(sealer: &SigningKey, chain: Chain, heads: &mut HeldHeads<impl HeadWriter>) -> Came {
    match seal_log(sealer, chain, heads).await {
        Ok(Outcome::Signed(written)) => Came::Signed(written),
        Ok(Outcome::Withheld(report)) => Came::Withheld(report.findings().len()),
        Err(refused) => Came::Refused(refused),
    }
}
