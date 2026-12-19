//! `GET /v1/walls/{wall}/heads/{number}`: the sealer's signed head of the wall at a number, read from the head store through the engine's
//! one reader of it.

use crate::sealed::{Sealed, field, held, text, whole};
use crate::setup::{Ask, Client, Server};
use base::id::{self, Uuid};
use contract::wire::Asked;
use seal::head::SignedHead;
use serde_json::Value;
use test_units::wall::shown;

/// The read of the head of `wall` at `number`.
fn head_of(wall: Uuid, number: i64) -> Result<Ask, String> {
    Ok(Ask::signing(wall, format!("/v1/walls/{wall}/heads/{number}"), Asked::Heads.numbered(wall, number).map_err(shown)?))
}

/// Each commit of the wall has its head read, and each is the sealer's signature of the wall, the number and the head, checked here under
/// the sealer's public key by the seal's own check.
#[test]
fn correct_each_signed_head_of_the_wall_is_read_and_holds_under_the_sealers_key() -> Result<(), String> {
    let sealed = Sealed::built()?;
    let wall = sealed.client.wall;
    if sealed.signed == 0 {
        return Err(format!("the sealer wrote no head of the wall {wall}"));
    }
    let commits = i64::try_from(sealed.signed).map_err(shown)?;
    let mut heads = Vec::new();
    for number in 1..=commits {
        let read = sealed.client.get(&sealed.server, &head_of(wall, number)?)?;
        let answer = read.answered("a signed head")?;
        if text(answer, "wall")? != wall.to_string() || whole(answer, "number")? != number {
            return Err(format!("the head at {number}: want the wall {wall} and the number {number}, got {answer:?}"));
        }
        let signed = SignedHead::parse(wall, number, &held(answer, "head")?, &held(answer, "signature")?).map_err(shown)?;
        let _published = signed.published(&support::project::sealer().key()).map_err(|why| format!("the head at {number} does not hold under the sealer's key: {why:?}"))?;
        heads.push(held(answer, "head")?);
    }
    let distinct: std::collections::BTreeSet<&Vec<u8>> = heads.iter().collect();
    if distinct.len() != heads.len() {
        return Err(format!("{commits} commits gave {} distinct heads", distinct.len()));
    }
    Ok(())
}

/// A number the sealer has not signed is refused JG1531; a path that is no whole number from 1 is refused JG1530.
#[test]
fn connected_a_head_nobody_signed_is_refused_jg1531_and_a_number_that_is_none_jg1530() -> Result<(), String> {
    let sealed = Sealed::built()?;
    let wall = sealed.client.wall;
    let past = i64::try_from(sealed.signed).map_err(shown)?.checked_add(1).ok_or_else(|| String::from("the commits are past a whole number"))?;
    sealed.client.get(&sealed.server, &head_of(wall, past)?)?.refused(404, "JG1531", "the head after the last signed")?;
    for written in ["0", "-1", "one", "1.5", "9223372036854775808"] {
        let ask = Ask::signing(wall, format!("/v1/walls/{wall}/heads/{written}"), Asked::Heads.hash(wall).map_err(shown)?);
        sealed.client.get(&sealed.server, &ask)?.refused(400, "JG1530", &format!("the head at {written:?}"))?;
    }
    Ok(())
}

/// A wall no head of which was written reads as no head, never as a head of nothing.
#[test]
fn connected_a_wall_the_sealer_has_not_signed_has_no_head_jg1531() -> Result<(), String> {
    let sealed = Sealed::unsigned()?;
    sealed.client.get(&sealed.server, &head_of(sealed.client.wall, 1)?)?.refused(404, "JG1531", "the first head of an unsigned wall")
}

/// A read signed by another secret under the key's id is refused as every read is: JG411.
#[test]
fn enforced_a_read_of_a_head_with_a_bad_signature_is_refused_jg411() -> Result<(), String> {
    let sealed = Sealed::built()?;
    sealed.client.forged(&sealed.server, &head_of(sealed.client.wall, 1)?)?.refused(403, "JG411", "the head read with another secret")
}

/// A key of one wall reads nothing of another: JG405; a wall the front does not hold: JG1505.
#[test]
fn isolated_a_read_of_the_head_of_another_wall_is_refused_jg405() -> Result<(), String> {
    let sealed = Sealed::built()?;
    let other = Client::found(&sealed.server)?;
    sealed.client.get(&sealed.server, &head_of(other.wall, 1)?)?.refused(403, "JG405", "the head read in another wall")?;
    sealed.client.get(&sealed.server, &head_of(id::issue(), 1)?)?.refused(404, "JG1505", "the head read in a wall the front does not hold")
}

/// The contract names the route, its proof header and the answer's fields from the type the reply is written from.
#[test]
fn compatible_the_contract_shows_the_heads_route_and_its_answer() -> Result<(), String> {
    let server = Server::start()?;
    let contract = server.send("GET", "/v1/contract", None, None)?;
    let routes = field(&contract.body, "routes")?.as_array().ok_or_else(|| String::from("no routes"))?;
    let named: Vec<&Value> = routes.iter().filter(|route| route.get("path").and_then(Value::as_str) == Some("/v1/walls/{wall}/heads/{number}")).collect();
    match named.as_slice() {
        [route] if route.get("method").and_then(Value::as_str) == Some("GET") && route.get("answer") == Some(&contract::anchored::HeadAnswer::schema()) && route.get("header").is_some() => Ok(()),
        other => Err(format!("the heads route in the contract: want one GET with a proof header and the answer's schema, got {other:?}")),
    }
}
