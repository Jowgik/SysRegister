//! A deploy whose file leaves out a kind the wall holds, over real HTTP (design.md 4.7): the kind is deprecated for three months by an act of
//! the wall, a caller written before the step is told of it and asked nothing, the developer moves the end by a body act, a file that holds
//! the kind again puts it back, and the platform's own Agent kind is never left out. The harness is the one of `tests/by_name`, read
//! through `#[path]` so there is one copy of it. No assert macro (clippy.toml): each check returns `Result<(), Failure>`.

#[path = "../by_name/harness.rs"]
mod harness;

use action::operation::Operation;
use base::time::{Date, MICROS_PER_SECOND, months_after};
use contract::names::Names;
use contract::wire::{Environment, ProofBody, base64};
use engine::command::Written;
use engine::kind_rules::ending::EndRefusal;
use harness::{Deployer, KeyedWall, Reply, Server};
use serde_json::{Value, json};
use serve::deploy::{Act, Deploy, DeployAnswer, Target};
use serve::kinds::KindEndAnswer;
use support::failure::{Failure, same};
use trigger::claim::Custom;

/// A definitions file of the kinds `names`, each a note that goes from draft to published.
fn file(names: &[&str]) -> String {
    let status = json!({"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": {"only": ["draft", "published"]}});
    let kinds: Vec<Value> = names
        .iter()
        .map(|name| {
            json!({
                "name": name, "atom": "entity", "access": "open", "state": "status", "first": "draft", "steps": [{"from": "draft", "to": "published"}],
                "facts": [{"name": "status", "sensitive": false, "required": true, "limits": status}],
            })
        })
        .collect();
    json!({"kinds": kinds}).to_string()
}

/// A product's project and its sandbox wall, which holds the kinds Memo and Note.
struct Product {
    server: Server,
    project: KeyedWall,
    sandbox: KeyedWall,
}

impl Product {
    fn made() -> Result<Self, Failure> {
        let server = Server::start()?;
        let project = KeyedWall::found(&server, &Environment::Live)?;
        let sandbox = KeyedWall::found_under(&server, &Environment::Sandbox, &project)?;
        let made = Self { server, project, sandbox };
        let _first = made.deploys(&["Memo", "Note"])?;
        Ok(made)
    }

    fn deployer(&self) -> Deployer<'_> {
        Deployer { server: &self.server, project: &self.project, wall: &self.sandbox, target: Target::Sandbox }
    }

    /// The deploy of a file of `names` run to its end: its last answer, done.
    fn deploys(&self, names: &[&str]) -> Result<DeployAnswer, Failure> {
        let mut answers = self.deployer().run(&file(names))?;
        match answers.pop() {
            Some(last) if last.done() => Ok(last),
            other => Err(Failure::unequal("the last answer of the deploy", "done", &other)),
        }
    }

    /// The end the kinds route shows of the kind `name`: none for one in force.
    fn end_shown(&self, name: &str) -> Result<Option<Value>, Failure> {
        let kinds = self.sandbox.kinds(&self.server)?;
        let listed = kinds.body.get("kinds").and_then(Value::as_array).ok_or_else(|| Failure::missing("kinds", &kinds))?;
        let held = listed.iter().find(|kind| kind.get("name").and_then(Value::as_str) == Some(name)).ok_or_else(|| Failure::missing("kind of the wall", &kinds).within(name))?;
        Ok(held.get("end").cloned())
    }

    /// The reply to a body act of the wall that takes the step `step` of the end of the kind Memo.
    fn steps(&self, step: &Value) -> Result<Reply, Failure> {
        let body = body("moves the end of the memos", "kind_end", json!({"kind": "Memo", "step": step}))?;
        self.sandbox.act_body_with_key(&self.server, &body, &Operation::Declare, Custom::Key(base::id::issue().to_string()))
    }

    /// The reply to a body act that starts a memo.
    fn starts_memo(&self) -> Result<Reply, Failure> {
        let status = Names::of(self.project.wall).attribute("status")?;
        let draft = json!({"attribute": status.to_string(), "value": {"type": "text", "value": "draft"}, "stance": "assert"});
        self.sandbox.act_body(&self.server, &body("starts a memo", "starts", json!([{"kind": "Memo", "version": 1_i64, "facts": [draft]}]))?, &Operation::Start)
    }
}

/// A body that asks for nothing but its part `part`, set to `value`.
fn body(reason: &str, part: &str, value: Value) -> Result<Value, Failure> {
    let mut body = json!({
        "reason": reason, "declarations": [], "kinds_declared": [], "nodes_begun": [], "transfers": [], "starts": [], "changes": [],
        "reads": [], "joins": [], "leaves": [], "keys_begun": [], "keys_ended": [], "trigger_facts": [], "trigger_under": "generic",
        "action_facts": [], "transaction_facts": [], "transaction_under": "generic", "call": "nothing",
    });
    let Some(parts) = body.as_object_mut() else {
        return Err(Failure::missing("object", &body));
    };
    let _earlier = parts.insert(String::from(part), value);
    Ok(body)
}

/// The time an act's reply shows, in microseconds.
fn time_of(reply: &Reply) -> Result<i64, Failure> {
    reply.body.get("time").and_then(Value::as_i64).ok_or_else(|| Failure::missing("time of the act", reply))
}

/// The one end `answer` shows, that of the kind Memo.
fn ending(answer: &DeployAnswer) -> Result<&KindEndAnswer, Failure> {
    match answer.kind_ends().map(|ends| (ends.left_out.as_slice(), ends.ending.as_slice())) {
        Some(([], [end])) if end.kind == "Memo" => Ok(end),
        other => Err(Failure::unequal("the kinds left out and the ends", "none left out, Memo ending", &other)),
    }
}

#[test]
fn correct_a_kind_the_file_leaves_out_is_deprecated_for_three_months_and_put_back_by_a_file_that_holds_it() -> Result<(), Failure> {
    let product = Product::made()?;
    let left = product.deploys(&["Note"])?;
    let end = ending(&left)?;
    same("where the kind stands", end.life.as_str(), "deprecated")?;
    // The step is the wall's one act of its own: its time is three months before the end the answer shows.
    let applied = left.applied().iter().map(|act| act.transaction.as_str()).collect::<Vec<_>>();
    let [transaction] = applied.as_slice() else { return Err(Failure::unequal("the acts the last call applied", "one", &applied)) };
    let proof = ProofBody::shown(&product.sandbox.proof(contract::wire::Asked::Outcome.hash(base::id::parse(transaction)?)?)?);
    let outcome = product.server.send("GET", &format!("/v1/walls/{}/outcomes/{transaction}", product.sandbox.wall), Some(&proof), None)?;
    same("the end, three months after the act", &end.ends, &months_after(time_of(&outcome)?, 3)?)?;
    same("the end the kinds route shows", &product.end_shown("Memo")?, &Some(json!({"kind": "Memo", "life": "deprecated", "ends": end.ends})))?;
    same("the end of a kind in force", &product.end_shown("Note")?, &None)?;
    // The founding's Agent kind is the platform's: no file holds it and none leaves it out.
    same("the end of the Agent kind", &product.end_shown("Agent")?, &None)?;
    let again = product.deploys(&["Note"])?;
    same("the end after the same file again", &ending(&again)?.ends, &end.ends)?;
    let back = product.deploys(&["Memo", "Note"])?;
    if let Some(ends) = back.kind_ends() {
        return Err(Failure::unequal("the ends once the file holds the kind again", "none", ends));
    }
    same("the end of the kind put back", &product.end_shown("Memo")?, &None)
}

#[test]
fn compatible_a_caller_that_does_not_sign_the_step_is_asked_none_and_told_the_kind_left_out() -> Result<(), Failure> {
    let product = Product::made()?;
    let proof = |wall: &KeyedWall| -> Result<_, Failure> { wall.proof(Deploy::asked(wall.wall, &Target::Sandbox)?) };
    let mut request = Deploy::request(&file(&["Note"]), &Target::Sandbox, product.sandbox.wall, &proof(&product.project)?, &proof(&product.sandbox)?, &[])?;
    // A body written before the step was names no `ends_kinds`.
    let _said = request.as_object_mut().and_then(|fields| fields.remove("ends_kinds")).ok_or_else(|| Failure::missing("ends_kinds", "the request of a deploy"))?;
    let answer = product.server.send("POST", &format!("/v1/walls/{}/deploy", product.project.wall), None, Some(&request))?.deployed()?;
    let told: Vec<&str> = answer.kind_ends().map(|ends| ends.left_out.iter().map(String::as_str).collect()).ok_or_else(|| Failure::missing("kinds left out", &answer))?;
    same("the deploy's end and the kinds it tells of", &(answer.done(), answer.next().len(), told), &(true, 0, vec!["Memo"]))?;
    // The same call of a caller that signs the step is asked it.
    let asked = product.deployer().call(&file(&["Note"]), &[])?.deployed()?;
    match asked.next() {
        [step] if step.act()? == Act::Deprecate && step.kind() == "Memo" && !asked.done() => Ok(()),
        other => Err(Failure::unequal("the steps", "one deprecate of Memo", other)),
    }
}

#[test]
fn enforced_the_developer_moves_the_end_by_a_body_act_and_an_end_already_passed_is_refused() -> Result<(), Failure> {
    let product = Product::made()?;
    let before = product.steps(&json!("kept"))?;
    before.refused(409, EndRefusal::KindNotDeprecated.code(), "a kind in force put back")?;
    let first = ending(&product.deploys(&["Note"])?)?.ends;
    for months in [2, 12] {
        let ends = months_after(first, months)?;
        let _moved = product.steps(&json!({"ends_at": ends}))?.applied("the end moved")?;
        same("the end the kinds route shows", &product.end_shown("Memo")?, &Some(json!({"kind": "Memo", "life": "deprecated", "ends": ends})))?;
    }
    product.steps(&json!({"ends_at": 1_i64}))?.refused(409, EndRefusal::KindEndPassed.code(), "an end in 1970")
}

/// Memos start until the end comes, and from then on a start is refused JG1297, its answer naming the unit, the kind and the day; a file that
/// holds the retired kind again is refused by the same code.
#[test]
fn enforced_a_retired_kind_starts_no_unit_and_no_file_puts_it_back() -> Result<(), Failure> {
    let product = Product::made()?;
    let _left = product.deploys(&["Note"])?;
    let started = product.starts_memo()?;
    same("the units of a start before the end", &started.units()?.len(), &1)?;
    let ends = time_of(&started)?.checked_add(MICROS_PER_SECOND).ok_or_else(|| Failure::overflow("a second after the start"))?;
    let _moved = product.steps(&json!({"ends_at": ends}))?.applied("the end moved to a second from now")?;
    let refused = loop {
        let reply = product.starts_memo()?;
        if reply.status == 200 && time_of(&reply)? < ends {
            continue;
        }
        break reply;
    };
    refused.refused(409, EndRefusal::KindRetired.code(), "a memo started from the end on")?;
    let says = refused.body.get("suggestions").and_then(Value::as_array).and_then(|each| each.first()).and_then(|first| first.get("says")).and_then(Value::as_str);
    if !says.is_some_and(|says| Date::of_time(ends).is_ok_and(|day| says.contains("`Memo`") && says.contains(&day.text()))) {
        return Err(Failure::missing("kind and the day it retired in the refusal", &refused));
    }
    same("the end the kinds route shows", &product.end_shown("Memo")?, &Some(json!({"kind": "Memo", "life": "retired", "ends": ends})))?;
    let answers = product.deployer().run(&file(&["Memo", "Note"]))?;
    let back = answers.last().and_then(DeployAnswer::refused).ok_or_else(|| Failure::missing("refused step that puts the kind back", &answers))?;
    same("the refusal of the kind put back", back.code(), EndRefusal::KindRetired.code())
}

/// A step signed with another secret ends no kind, and a wall whose own founding is not proven holds none.
#[test]
fn enforced_a_step_no_key_proves_ends_no_kind() -> Result<(), Failure> {
    let product = Product::made()?;
    let unfounded = KeyedWall::found_unproven(&product.server, Environment::Sandbox)?;
    same("the code of a founding no key proves", &unfounded.body.get("code"), &Some(&json!("JG661")))?;
    let sent = body("deprecates the memos", "kind_end", json!({"kind": "Memo", "step": "deprecated"}))?.to_string();
    let hash = Written::hash_of(sent.as_bytes())?;
    let act = json!({"body": sent, "hash": base64(&hash), "proof": ProofBody::shown(&product.sandbox.forged(hash)?)});
    product.server.send("POST", &format!("/v1/walls/{}/acts", product.sandbox.wall), None, Some(&act))?.refused(403, "JG411", "a step signed with another secret")?;
    same("the end of the kind after it", &product.end_shown("Memo")?, &None)
}
