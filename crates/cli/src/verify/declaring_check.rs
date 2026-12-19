//! Checks a kind's declaring act.

use crate::Failure;
use crate::verify::files::{file, sealer};
use crate::verify::refused::ruled;
use base::id;
use contract::anchored::DeclaringAnswer;
use contract::wire;
use engine::kind_rules::carried::{Act, Carried};
use engine::kind_rules::declaring::Declaring;
use engine::kind_rules::refusal::Rule;
use engine::kind_rules::row::Projected;
use serde_json::{Value, json};

/// `verify declaring`: the declaring act in the file `declaring`, proved against the sealer's key in the file `sealer_file`, and the
/// version it carries read back: the project's own declaration, by the wall that sealed it, of the kind and version the file names.
///
/// # Errors
/// As `sealer`; the wire's refusal of a file that is not the declaring act's JSON or whose bytes are not base64; the refusals of
/// `Declaring::decode` and `Declaring::proves`; the refusals of `Carried::stored`; `DeclaringActNotTheVersion` (JG1294) when the
/// act is not the project's declaration of the kind and version the file names.
pub fn declaring(sealer_file: &str, declaring: &str) -> Result<Value, Failure> {
    let key = sealer(sealer_file)?;
    let answer: DeclaringAnswer = wire::json(&file(declaring)?).map_err(Failure::refused)?;
    let held = Declaring::decode(&wire::bytes(&answer.encoded).map_err(Failure::refused)?).map_err(ruled)?;
    let action = held.proves(&key).map_err(ruled)?;
    let transaction = id::parse(&answer.transaction).map_err(Failure::refused)?;
    let restored = Carried::stored(action.wall(), transaction, action.facts().iter().map(|fact| (fact.attribute(), fact.value()))).map_err(ruled)?;
    let row = restored.row();
    let declared = restored.act() == Act::Declared && row.project() == Projected::By(action.wall()) && row.name() == answer.kind && row.version() == answer.version;
    if !declared {
        return Err(ruled(Rule::DeclaringActNotTheVersion));
    }
    let block = held.block();
    Ok(json!({
        "check": "declaring",
        "wall": action.wall().to_string(),
        "kind": row.name(),
        "version": row.version(),
        "block": {"number": block.sequence(), "head": wire::base64(&block.head())},
    }))
}
