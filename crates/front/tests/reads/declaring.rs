//! `GET /v1/walls/{wall}/kinds/{kind}/declaring`: the act that carried the kind's version in force, as its wall sealed it: the action, the
//! block, the proof of the action's leaf among the block's leaves and the sealer's signature, each checked here by the seal's own checks.

use crate::sealed::{Sealed, field, held, text, whole};
use crate::setup::{Ask, Client, Server};
use base::id::{self, Uuid};
use contract::wire::Asked;
use seal::head::SignedHead;
use seal::table::Table;
use seal::tree::Proof;
use serde_json::Value;
use test_units::wall::shown;

/// The read of the declaring of the kind `kind` (a name that needs no percent-encoding) of `wall`.
fn declaring_of(wall: Uuid, kind: &str) -> Result<Ask, String> {
    Ok(Ask::signing(wall, format!("/v1/walls/{wall}/kinds/{kind}/declaring"), Asked::Declaring.named(wall, kind).map_err(shown)?))
}

/// The 32 bytes of a hash.
fn hash_of(bytes: &[u8]) -> Result<[u8; 32], String> {
    <[u8; 32]>::try_from(bytes).map_err(|_length| format!("{} bytes are no hash of 32", bytes.len()))
}

/// The wall's own kind, Agent, declared by the founding act: its action, its block, its proof and its signature are read, and every part
/// holds against the others by the seal's own checks, with nothing taken from the front's word.
#[test]
fn correct_the_declaring_of_a_kind_is_read_whole_and_each_part_holds_against_the_others() -> Result<(), String> {
    let sealed = Sealed::built()?;
    let wall = sealed.client.wall;
    let kinds = sealed.client.get(&sealed.server, &Ask::of(wall, "kinds", Asked::Kinds, wall)?)?;
    let listed = field(kinds.answered("the kinds")?, "kinds")?.as_array().ok_or_else(|| String::from("no kinds"))?;
    let agent = listed.iter().find(|kind| kind.get("name").and_then(Value::as_str) == Some("Agent")).ok_or_else(|| format!("no Agent in {listed:?}"))?;
    let read = sealed.client.get(&sealed.server, &declaring_of(wall, "Agent")?)?;
    let answer = read.answered("the declaring of Agent")?;
    if text(answer, "wall")? != wall.to_string() || text(answer, "kind")? != "Agent" || whole(answer, "version")? != whole(agent, "version")? || text(answer, "transaction")? != text(agent, "transaction")? {
        return Err(format!("the declaring: want the kinds route's Agent {agent:?} of the wall {wall}, got {answer:?}"));
    }
    let (action, block, proof) = (field(answer, "action")?, field(answer, "block")?, field(answer, "proof")?);
    // The signature is the sealer's over the block's wall, number and head, and the head the heads route shows at that number.
    let (sequence, head) = (whole(block, "sequence")?, held(block, "head")?);
    let signed = SignedHead::parse(wall, sequence, &head, &held(answer, "signature")?).map_err(shown)?;
    let _published = signed.published(&support::project::sealer().key()).map_err(|why| format!("the block's signature does not hold under the sealer's key: {why:?}"))?;
    let shown_head = sealed.client.get(&sealed.server, &Ask::signing(wall, format!("/v1/walls/{wall}/heads/{sequence}"), Asked::Heads.numbered(wall, sequence).map_err(shown)?))?;
    if held(shown_head.answered("the head of the block")?, "signature")? != held(answer, "signature")? || held(shown_head.answered("the head of the block")?, "head")? != head {
        return Err(format!("the heads route at {sequence} does not show the block's head and the declaring's signature: {shown_head:?} against {answer:?}"));
    }
    // The proof leads from the action's leaf to the root the block holds for the actions table, in a tree of that table's count.
    let entries = field(block, "entries")?.as_array().ok_or_else(|| String::from("no entries"))?;
    let actions = entries.iter().find(|entry| entry.get("table").and_then(Value::as_str) == Some(Table::Actions.name())).ok_or_else(|| format!("the block holds no actions table: {block:?}"))?;
    let path = field(proof, "path")?.as_array().ok_or_else(|| String::from("no path"))?;
    let siblings: Vec<[u8; 32]> = path
        .iter()
        .map(|sibling| sibling.as_str().ok_or_else(|| String::from("a sibling is no text")).and_then(|encoded| contract::wire::bytes(encoded).map_err(shown)).and_then(|raw| hash_of(&raw)))
        .collect::<Result<_, String>>()?;
    let index = usize::try_from(whole(proof, "index")?).map_err(shown)?;
    if whole(proof, "size")? != whole(actions, "count")? {
        return Err(format!("the proof's size and the block's count of actions differ: {proof:?} against {actions:?}"));
    }
    Proof::parse(index, whole(proof, "size")?, siblings).map_err(shown)?.verify(hash_of(&held(action, "leaf")?)?, hash_of(&held(actions, "root")?)?).map_err(|why| format!("the action's leaf does not reach the block's root: {why:?}"))?;
    // The action is the one the wall's kind came from: realized under a kind, stating facts, in this wall's node.
    if text(action, "id")?.is_empty() || text(action, "kind")?.is_empty() || field(action, "facts")?.as_array().is_none() {
        return Err(format!("the action: want its id, its kind and its facts, got {action:?}"));
    }
    Ok(())
}

/// A kind no act of the wall declared is refused JG1529, as the units route refuses it; a kind whose block the sealer has not signed yet is
/// refused JG1531, never shown without its signature.
#[test]
fn connected_a_kind_nobody_declared_is_refused_jg1529_and_one_not_signed_yet_jg1531() -> Result<(), String> {
    let sealed = Sealed::built()?;
    sealed.client.get(&sealed.server, &declaring_of(sealed.client.wall, "Nothing")?)?.refused(404, "JG1529", "the declaring of a kind nobody declared")?;
    let unsigned = Sealed::unsigned()?;
    unsigned.client.get(&unsigned.server, &declaring_of(unsigned.client.wall, "Agent")?)?.refused(404, "JG1531", "the declaring of a kind whose block no head signs")
}

/// A read signed by another secret under the key's id is refused as every read is: JG411.
#[test]
fn enforced_a_read_of_a_declaring_with_a_bad_signature_is_refused_jg411() -> Result<(), String> {
    let sealed = Sealed::built()?;
    sealed.client.forged(&sealed.server, &declaring_of(sealed.client.wall, "Agent")?)?.refused(403, "JG411", "the declaring read with another secret")
}

/// A key of one wall reads nothing of another: JG405; a wall the front does not hold: JG1505.
#[test]
fn isolated_a_read_of_the_declaring_of_another_wall_is_refused_jg405() -> Result<(), String> {
    let sealed = Sealed::built()?;
    let other = Client::found(&sealed.server)?;
    sealed.client.get(&sealed.server, &declaring_of(other.wall, "Agent")?)?.refused(403, "JG405", "the declaring read in another wall")?;
    sealed.client.get(&sealed.server, &declaring_of(id::issue(), "Agent")?)?.refused(404, "JG1505", "the declaring read in a wall the front does not hold")
}

/// The contract names the route, its proof header and the answer's fields from the type the reply is written from.
#[test]
fn compatible_the_contract_shows_the_declaring_route_and_its_answer() -> Result<(), String> {
    let server = Server::start()?;
    let contract = server.send("GET", "/v1/contract", None, None)?;
    let routes = field(&contract.body, "routes")?.as_array().ok_or_else(|| String::from("no routes"))?;
    let named: Vec<&Value> = routes.iter().filter(|route| route.get("path").and_then(Value::as_str) == Some("/v1/walls/{wall}/kinds/{kind}/declaring")).collect();
    match named.as_slice() {
        [route] if route.get("method").and_then(Value::as_str) == Some("GET") && route.get("answer") == Some(&contract::anchored::DeclaringAnswer::schema()) && route.get("header").is_some() => Ok(()),
        other => Err(format!("the declaring route in the contract: want one GET with a proof header and the answer's schema, got {other:?}")),
    }
}
