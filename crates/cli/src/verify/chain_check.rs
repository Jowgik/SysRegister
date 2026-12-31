//! Checks a wall's exported chain.

use crate::Failure;
use crate::verify::files::file;
use crate::verify::refused::sealed;
use crate::verify::shown_head::shown;
use base::id;
use contract::anchored::BlockAnswer;
use contract::export::{ExportDumpAnswer, Format, HistoryAnswer};
use contract::wire;
use engine::refusal::Refusal as EngineRefusal;
use seal::publish::{Publication, Published};
use seal::tip::Last;
use seal::verify::{Chain, Verdict};
use serde_json::{Value, json};

/// The one place the export's format plugs in: the wall's blocks as the history file holds them, each as the store gives it
/// (`seal::block::Stored`), in the order held, under the wall the export names. Format 2 holds them (`HistoryAnswer`), each read back
/// by the contract's one reading of a block (`BlockAnswer::stored`), and nothing of them is checked here. The dump of format 1
/// (`serve::export`, `ExportDumpAnswer`) holds the wall's tables only, with no block, head, leaf or command, so no chain is read from
/// it: it is refused with its format, never read as a wall with no blocks.
///
/// # Errors
/// `HistoryWithoutChain` with the format of a history that is not of format 2 or holds no signed history; the refusal of the wall's
/// id; the refusals of `BlockAnswer::stored`.
fn chain_of(answer: &ExportDumpAnswer) -> Result<Chain, Failure> {
    match &answer.history {
        Some(history) if answer.format == Format::SignedHistory.number() => {
            let wall = id::parse(&answer.wall).map_err(Failure::refused)?;
            let blocks = history.blocks.iter().map(BlockAnswer::stored).collect::<Result<Vec<_>, _>>().map_err(Failure::refused)?;
            Ok(Chain::of(wall, blocks))
        }
        Some(HistoryAnswer { .. }) | None => Err(Failure::HistoryWithoutChain(answer.format)),
    }
}

/// `verify chain`: the chain of the history in the file `history`, walked against the head `published`, whose signature is the sealer's.
///
/// # Errors
/// `VerifyFileUnread`; the wire's refusal of a history that is not the export's JSON; the refusals of `chain_of`; the seal's
/// `OfAnotherWall` when the head is of another wall than the chain; the engine's `ChainNotIntact` (JG720) with the seal's report of
/// every finding, the first failing block first.
pub fn chain(published: &Published, history: &str) -> Result<Value, Failure> {
    let answer: ExportDumpAnswer = wire::json(&file(history)?).map_err(Failure::refused)?;
    let held = chain_of(&answer)?;
    let blocks = held.blocks().len();
    match held.intact(&Publication::Latest(published.clone())).map_err(sealed)? {
        Verdict::Intact(intact) => {
            let last = match intact.last() {
                Last::Nothing => Value::Null,
                Last::Sealed { sequence, head: sealed_head } => json!({"number": sequence, "head": wire::base64(&sealed_head)}),
            };
            Ok(json!({"check": "chain", "wall": intact.wall().to_string(), "blocks": blocks, "last": last, "published": shown(published)}))
        }
        Verdict::Tampered(report) => Err(Failure::refused(EngineRefusal::ChainNotIntact(Box::new(report)))),
    }
}
