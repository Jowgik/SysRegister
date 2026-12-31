//! Whose bytes a command's are decides the code they are refused with (founder, 2026-12-30: "two codes. each code will correspond to one
//! error. fix them"; ADR 0005 section 5): bytes a caller sent are answered 400 with the caller's code, and the same bytes in a stored row
//! are refused with the stored row's code, whose class is internal. Each of the 25 faults both can hold is read from the two sources, by
//! the one decoder of its part; malformed commands are sent to a front in this process; and a stored command's row is read changed. Tests
//! use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use action::operation::Operation;
use base::RefusalClass;
use base::codec::{Caller, Part, Put as _, Take as _};
use base::fact::{FactValue, Need};
use base::id;
use base::mark::Read;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use engine::command::Command;
use engine::command::bytes::FoundsCase;
use engine::recorded::row::CommandRow;
use engine::walls::Anchor;
use hyper::Request;
use node::change::Step;
use node::fact::Ask;
use node::link::Beginning;
use node::member::Member;
use operators::rule::{Filter, Fold, Holder, OperandCase, Operator, SpanType};
use operators::value::ValueCase;
use record::start::Pinned;
use serde_json::{Value, json};
use serve::{Front, Settings};
use std::sync::Arc;
use store::stored::{Cell, Reads, Row, Stored};
use support::database::Database;
use support::failure::{Failure, same};
use support::project::{Portal, World, run, sealer};
use trigger::claim::Custom;
use trigger::key::OriginKey;
use trigger::source::Caused;
use unit::records::Sensitivity;

/// A number no table of cases holds.
const NO_CASE: i64 = 99;

/// Where the case of the custom key stands in a delivered claim's bytes: after its five ids and its payload.
const CUSTOM_AT: usize = 5 * 16 + 32;

/// What a refusal shows of itself: its code and its class.
#[derive(Debug, PartialEq, Eq)]
struct Shown {
    code: &'static str,
    class: RefusalClass,
}

/// What the same bytes are refused with, read as the store's and as a caller's; none when they were read.
#[derive(Debug, PartialEq, Eq)]
struct Pair {
    stored: Option<Shown>,
    sent: Option<Shown>,
}

/// What a refusal of the crate `$of` shows, by its own code and class.
macro_rules! shown {
    ($of:ty) => {
        |refusal: &$of| Shown { code: refusal.code(), class: refusal.class() }
    };
}

/// The two refusals, each shown by `shown`.
fn pair<T, R>(stored: Result<T, R>, sent: Result<T, R>, shown: fn(&R) -> Shown) -> Pair {
    Pair { stored: stored.err().as_ref().map(shown), sent: sent.err().as_ref().map(shown) }
}

/// The part `bytes` are of, read by its one decoder as the store's and as a caller's.
fn read<P: Part>(bytes: &[u8], shown: fn(&P::Refusal) -> Shown) -> Pair {
    let mut stored = bytes;
    let mut sent = Caller::over(bytes);
    pair(P::take(&mut stored), P::take(&mut sent), shown)
}

/// The command `bytes` are of, read as the store's and as a caller's.
fn command(bytes: &[u8]) -> Pair {
    pair(Command::decode(bytes), Command::decode_sent(bytes), shown!(engine::refusal::Refusal))
}

/// The two codes of one fault: the stored row's, of class internal, and the caller's, of class malformed.
fn two(stored: &'static str, sent: &'static str) -> Pair {
    Pair { stored: Some(Shown { code: stored, class: RefusalClass::Internal }), sent: Some(Shown { code: sent, class: RefusalClass::Malformed }) }
}

/// The bytes `written` writes.
fn bytes(written: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
    let mut put = Vec::new();
    written(&mut put);
    put
}

/// A value's bytes: the number of its type, then what it holds.
fn value(fact_type: i64, held: &[u8]) -> Vec<u8> {
    bytes(|put| {
        put.number(fact_type);
        put.bytes(held);
    })
}

/// The bytes of a sealed command whose hash is three bytes.
fn short_hash() -> Vec<u8> {
    value(4, &[1, 2, 3])
}

/// A command of `world` that ends a key: one operation, which its claim names, as the signer asks.
fn ends_a_key(world: &World) -> Result<Command, Failure> {
    Ok(world.command("ends a key")?.ending_key(id::issue()))
}

/// The bytes of a signed command of `world`.
fn signed(world: &World) -> Result<Vec<u8>, Failure> {
    Ok(ends_a_key(world)?.encode()?)
}

/// The bytes of a command of `world` signed over a body: its case, a claim with its proof, an empty body and no id.
fn over_a_body(world: &World) -> Result<Vec<u8>, Failure> {
    let received = ends_a_key(world)?.signed()?;
    Ok(bytes(|put| {
        put.number(3);
        received.put(put);
        put.bytes(&[]);
        put.count(0);
    }))
}

/// The bytes of a signed command of `world` whose custom key's case is no case.
fn custom_changed(world: &World) -> Result<Vec<u8>, Failure> {
    let whole = signed(world)?;
    let (before, after) = whole.split_at_checked(8 + CUSTOM_AT).ok_or_else(|| Failure::missing("claim before its custom key", &whole))?;
    let (_case, rest) = after.split_at_checked(8).ok_or_else(|| Failure::missing("case of the custom key", &whole))?;
    Ok([before, NO_CASE.to_be_bytes().as_slice(), rest].concat())
}

#[test]
fn correct_each_fault_of_a_part_has_a_stored_rows_code_and_a_callers() -> Result<(), Failure> {
    let kind = Pinned::of("expire jobs", 1)?;
    let number = bytes(|put| put.number(NO_CASE));
    let decision = bytes(|put| {
        put.number(2);
        put.id(id::issue());
        put.number(NO_CASE);
    });
    let caused = |case: i64| {
        bytes(|put| {
            kind.put(put);
            put.number(case);
        })
    };
    let memberless = bytes(|put| {
        put.id(id::issue());
        put.id(id::issue());
        put.count(0);
        put.count(0);
        put.count(0);
        kind.put(put);
    });
    let base = shown!(base::refusal::Refusal);
    let node = shown!(node::refusal::Refusal);
    let trigger = shown!(trigger::refusal::Refusal);
    let operator = shown!(operators::refusal::Refusal);

    same("a body cut short", &read::<FactValue>(&[0], base), &two("JG219", "JG1907"))?;
    same("a need", &pair(Need::from_number(NO_CASE), Need::taken::<Caller<'_>>(NO_CASE), base), &two("JG216", "JG1908"))?;
    same("a number of one byte", &read::<FactValue>(&value(6, &[1]), base), &two("JG318", "JG1909"))?;
    same("a decimal of one byte", &read::<FactValue>(&value(7, &[1]), base), &two("JG318", "JG1909"))?;
    same("a yes/no of 2", &read::<FactValue>(&value(3, &[2]), base), &two("JG319", "JG1910"))?;
    same("a text that is not UTF-8", &read::<FactValue>(&value(4, &[0xFF]), base), &two("JG320", "JG1911"))?;
    same("a source case", &read::<Caused>(&caused(NO_CASE), trigger), &two("JG424", "JG1912"))?;
    same("a custom key case", &read::<Custom>(&number, trigger), &two("JG429", "JG1913"))?;
    same("a cause that is signed", &read::<Caused>(&caused(1), trigger), &two("JG430", "JG1914"))?;
    same("a member's atom", &read::<Member>(&number, node), &two("JG1041", "JG1918"))?;
    same("a step", &pair(Step::from_number(NO_CASE), Step::taken::<Caller<'_>>(NO_CASE), node), &two("JG1042", "JG1919"))?;
    same("an ask", &read::<Ask>(&number, node), &two("JG1043", "JG1920"))?;
    same("a decision", &read::<Ask>(&decision, node), &two("JG1044", "JG1921"))?;
    same("a node begun with no member", &read::<Beginning>(&memberless, node), &two("JG1045", "JG1922"))?;
    let operation = pair(Operation::from_number(NO_CASE), Operation::taken::<Caller<'_>>(NO_CASE), shown!(action::refusal::Refusal));
    same("an operation", &operation, &two("JG1114", "JG1923"))?;
    let mark = pair(Sensitivity::from_number(NO_CASE), Sensitivity::taken::<Caller<'_>>(NO_CASE), shown!(unit::refusal::Refusal));
    same("a mark", &mark, &two("JG1237", "JG1924"))?;
    same("an operator", &pair(Operator::from_number(NO_CASE), Operator::taken::<Caller<'_>>(NO_CASE), operator), &two("JG1328", "JG1925"))?;
    same("a holder", &pair(Holder::from_number(NO_CASE), Holder::taken::<Caller<'_>>(NO_CASE), operator), &two("JG1337", "JG1926"))?;
    same("a range type", &pair(SpanType::from_number(NO_CASE), SpanType::taken::<Caller<'_>>(NO_CASE), operator), &two("JG1338", "JG1927"))?;
    same("a fold", &pair(Fold::from_number(NO_CASE), Fold::taken::<Caller<'_>>(NO_CASE), operator), &two("JG1339", "JG1928"))?;
    same("an operand", &pair(OperandCase::from_number(NO_CASE), OperandCase::taken::<Caller<'_>>(NO_CASE), operator), &two("JG1342", "JG1929"))?;
    same("a value", &pair(ValueCase::from_number(NO_CASE), ValueCase::taken::<Caller<'_>>(NO_CASE), operator), &two("JG1343", "JG1930"))?;
    same("a condition", &read::<Filter>(&number, operator), &two("JG1344", "JG1931"))?;
    same("a condition of several kinds", &read::<Filter>(&bytes(|put| put.number(3)), operator), &two("JG1344", "JG1931"))
}

#[test]
fn correct_each_fault_of_a_whole_command_has_a_stored_rows_code_and_a_callers() -> Result<(), Failure> {
    let world = World::new();
    let whole = signed(&world)?;
    same("a whole command", &command(&whole), &Pair { stored: None, sent: None })?;
    let mut longer = whole;
    longer.push(0);
    same("a byte after the command", &command(&longer), &two("JG219", "JG1907"))?;
    let founds = pair(FoundsCase::from_number(NO_CASE), FoundsCase::taken::<Caller<'_>>(NO_CASE), shown!(engine::recorded::fault::Fault));
    same("what an act is to its wall", &founds, &two("JG682", "JG1915"))?;
    same("the case of a trigger", &command(&NO_CASE.to_be_bytes()), &two("JG682", "JG1915"))?;
    same("a sealed command's hash of three bytes", &command(&short_hash()), &two("JG686", "JG1916"))?;
    same("a command signed over a body", &command(&over_a_body(&world)?), &two("JG695", "JG1917"))?;
    same("a claim's custom key case", &command(&custom_changed(&world)?), &two("JG429", "JG1913"))
}

/// The stored command's row whose bytes are `held`, read as the store reads a row.
fn stored_row(held: &[u8]) -> Result<CommandRow<Read>, Failure> {
    let cells = [Cell::Bytes(id::issue().as_bytes().to_vec()), Cell::Bytes(id::issue().as_bytes().to_vec()), Cell::Bytes(held.to_vec())];
    Ok(CommandRow::<Read>::read(&Row::of(CommandRow::<Read>::columns(), &cells))?)
}

#[test]
fn audited_a_stored_command_changed_outside_the_engine_is_refused_with_the_stored_rows_code() -> Result<(), Failure> {
    let world = World::new();
    let whole = signed(&world)?;
    let kept = stored_row(&whole)?.command()?;
    same("the bytes of a stored command read back", &kept.encode()?, &whole)?;
    let short = whole.split_last().map(|(_last, before)| before.to_vec()).ok_or_else(|| Failure::missing("byte to cut", &whole))?;
    for (what, changed, code) in [
        ("a byte cut from the row", short, "JG219"),
        ("the custom key's case changed", custom_changed(&world)?, "JG429"),
        ("the trigger's case changed", NO_CASE.to_be_bytes().to_vec(), "JG682"),
    ] {
        let refused = stored_row(&changed)?.command().err().map(|refusal| Shown { code: refusal.code(), class: refusal.class() });
        if refused != Some(Shown { code, class: RefusalClass::Internal }) {
            return Err(Failure::unequal("the stored row's code", &code, &refused).within(what));
        }
    }
    Ok(())
}

/// One request answered by the front, through the door its listener uses: the status and the JSON.
async fn sent(front: &Front, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<(u16, Value), Failure> {
    let (method, text) = match body {
        Some(json) => ("POST", json.to_string()),
        None => ("GET", String::new()),
    };
    let mut request = Request::builder().method(method).uri(path);
    if let Some(proof) = proof {
        request = request.header("jowgik-proof", proof.to_string());
    }
    let answer = front.answer_read(request.body(Ok(text.into_bytes())).map_err(|why| Failure::standing("a request that could not be made", &[why]))?).await;
    Ok((answer.status().as_u16(), serde_json::from_str(answer.body()).map_err(|why| Failure::from(why).within(answer.body()))?))
}

#[test]
fn enforced_a_malformed_command_sent_to_the_front_is_a_400_with_the_callers_code_and_words() -> Result<(), Failure> {
    run(async {
        let databases = [Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?];
        let [sandbox, live, keys] = &databases;
        let secret: Vec<u8> = id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect();
        let public = STANDARD.encode(OriginKey::public_of(&secret)?);
        let settings = Settings::new(String::from("127.0.0.1:0"), sandbox.url().to_owned(), live.url().to_owned(), public, keys.url().to_owned());
        let anchor = Anchor::new(Arc::new(::sealer::store::MemoryHeads::signed_by(sealer().key())), sealer().key());
        let front = Front::start(&settings, anchor).await?;
        let (_status, platform) = sent(&front, "/v1/platform", None, None).await?;
        let portal = Portal::of(&platform, &secret)?;
        let asked = json!({"environment": "sandbox"});
        let (_issued, issued) = sent(&front, "/v1/walls", Some(&portal.proof("POST", "/v1/walls", Some(&asked))?), Some(&asked)).await?;
        let wall = issued.get("wall").and_then(Value::as_str).ok_or_else(|| Failure::missing("wall issued", &issued))?;
        let acts = format!("/v1/walls/{wall}/acts");

        let world = World::new();
        let base_words = base::refusal::Refusal::SentBodyMalformed.words();
        for (what, malformed, code) in [
            ("no byte", Vec::new(), "JG1907"),
            ("a trigger's case no case has", NO_CASE.to_be_bytes().to_vec(), "JG1915"),
            ("a sealed command's hash of three bytes", short_hash(), "JG1916"),
            ("a command signed over a body", over_a_body(&world)?, "JG1917"),
            ("a custom key's case no case has", custom_changed(&world)?, "JG1913"),
        ] {
            let (status, answer) = sent(&front, &acts, None, Some(&json!({"command": STANDARD.encode(&malformed)}))).await?;
            let shown = (status, answer.get("code").and_then(Value::as_str), answer.get("class").and_then(Value::as_str));
            if shown != (400, Some(code), Some("malformed")) {
                return Err(Failure::unequal("the status, the code and the class", &(400_u16, code, "malformed"), &answer).within(what));
            }
            if code == "JG1907" {
                let base::words::Said::Own(owned) = &base_words else {
                    return Err(Failure::missing("words of the code", &base_words));
                };
                same("the words of the code", &(answer.get("says").and_then(Value::as_str), answer.get("next").and_then(Value::as_str)), &(Some(owned.says()), Some(owned.next())))?;
            }
        }
        Ok(())
    })
}
