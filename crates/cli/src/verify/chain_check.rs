//! Checks a wall's exported chain.

use crate::Failure;
use crate::verify::files::{file, published, sealer};
use crate::verify::refused::sealed;
use crate::verify::shown_head::shown;
use contract::export::ExportDumpAnswer;
use contract::wire;
use engine::refusal::Refusal as EngineRefusal;
use seal::publish::Publication;
use seal::tip::Last;
use seal::verify::{Chain, Verdict};
use serde_json::{Value, json};

/// The one place the export's format plugs in: the wall's blocks as the history file holds them, each as the store gives it
/// (`seal::block::Stored`), in the order held. The dump of format 1 (`serve::export`, `ExportDumpAnswer`) holds the wall's tables
/// only, with no block, head, leaf or command, so no chain is read from it: it is refused with its format, never read as a wall with
/// no blocks.
///
/// # Errors
/// `HistoryWithoutChain` with the format of a history that holds no blocks.
fn chain_of(history: &ExportDumpAnswer) -> Result<Chain, Failure> {
    Err(Failure::HistoryWithoutChain(history.format))
}

/// `verify chain`: the chain of the history in the file `history`, walked against the head in the file `head`, signed by the sealer
/// whose key is in the file `sealer_file`.
///
/// # Errors
/// As `sealer` and `published`; the wire's refusal of a history that is not the export's JSON; `HistoryWithoutChain`; the seal's
/// `OfAnotherWall` when the head is of another wall than the chain; the engine's `ChainNotIntact` (JG720) with the seal's report of
/// every finding, the first failing block first.
pub fn chain(sealer_file: &str, head: &str, history: &str) -> Result<Value, Failure> {
    let published = published(&sealer(sealer_file)?, head)?;
    let answer: ExportDumpAnswer = wire::json(&file(history)?).map_err(Failure::refused)?;
    let held = chain_of(&answer)?;
    let blocks = held.blocks().len();
    match held.intact(&Publication::Latest(published.clone())).map_err(sealed)? {
        Verdict::Intact(intact) => {
            let last = match intact.last() {
                Last::Nothing => Value::Null,
                Last::Sealed { sequence, head: sealed_head } => json!({"number": sequence, "head": wire::base64(&sealed_head)}),
            };
            Ok(json!({"check": "chain", "wall": intact.wall().to_string(), "blocks": blocks, "last": last, "published": shown(&published)}))
        }
        Verdict::Tampered(report) => Err(Failure::refused(EngineRefusal::ChainNotIntact(Box::new(report)))),
    }
}
