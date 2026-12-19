//! The deploy (step 3) over real HTTP: a project and a sandbox wall founded, the file's kinds declared in the project and the wall moved to
//! them by its own act, and a move refused with every unit that breaks it named. Every refusal is asserted by its exact code.

use crate::definitions::{Kind, fact, file, text_limits};
use crate::harness::{Deployer, Reply, Server, Wall, shown};
use action::operation::Operation;
use base::id::Uuid;
use serve::deploy::{Deploy, DeployAnswer, Target};
use contract::names::Names;
use contract::wire::{Asked, Environment};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use trigger::claim::Custom;
use unit::shelf::Body;
use unit::triggers::{Origin, Trigger};

/// The engine's code of a move that units break.
const MOVE_BREAKS_UNIT: &str = "JG1259";

/// A project wall (live) and a developer's sandbox wall under it, each founded by its own key.
struct Product {
    server: Server,
    project: Wall,
    sandbox: Wall,
}

impl Product {
    fn made() -> Result<Self, String> {
        let server = Server::start()?;
        let project = Wall::found(&server, Environment::Live)?;
        let sandbox = Wall::found_under(&server, Environment::Sandbox, &project)?;
        Ok(Self { server, project, sandbox })
    }

    fn deployer(&self) -> Deployer<'_> {
        Deployer { server: &self.server, project: &self.project, wall: &self.sandbox, target: Target::Sandbox }
    }
}

/// A note kind of the three states a note may hold, with the steps `steps` and the extra facts `extra`.
fn note(steps: &str, extra: Vec<String>) -> Kind {
    let mut kind = Kind::note("Note");
    kind.steps = String::from(steps);
    kind.facts = vec![fact("status", false, true, &text_limits(&json!({"only": ["draft", "published", "archived"]}))), fact("title", false, true, &text_limits(&json!("any")))];
    kind.facts.extend(extra);
    kind
}

/// The first version of the file: a note that goes from draft to published and back.
fn first() -> String {
    file(&[note(r#"[{"from": "draft", "to": "published"}, {"from": "published", "to": "draft"}]"#, Vec::new())])
}

/// The versions of the file's kinds the wall holds as the kinds route shows them, by the kind's name: the Agent kind every wall's founding
/// declares for itself is not the file's.
fn versions(wall: &Wall, server: &Server) -> Result<Vec<(String, i64)>, String> {
    let kinds = wall.kinds(server)?;
    let listed = kinds.body.get("kinds").and_then(Value::as_array).ok_or_else(|| format!("no kinds in {kinds:?}"))?;
    let mut held = Vec::new();
    for kind in listed {
        let name = kind.get("name").and_then(Value::as_str).ok_or_else(|| format!("no name in {kind:?}"))?;
        let version = kind.get("version").and_then(Value::as_i64).ok_or_else(|| format!("no version in {kind:?}"))?;
        if name != "Agent" {
            held.push((String::from(name), version));
        }
    }
    Ok(held)
}

/// The facts of a unit by the attribute of `name` in the project: a text, as a note states it.
fn stated(project: Uuid, name: &str, words: &str) -> Result<Value, String> {
    let attribute = Names::of(project).attribute(name).map_err(shown)?;
    Ok(json!({"attribute": attribute.to_string(), "value": {"type": "text", "value": words}, "stance": "assert"}))
}

/// A body that asks for nothing: its reason and every part present, empty.
fn body(reason: &str) -> Value {
    json!({
        "reason": reason,
        "declarations": [],
        "kinds_declared": [],
        "nodes_begun": [],
        "transfers": [],
        "starts": [],
        "changes": [],
        "reads": [],
        "joins": [],
        "leaves": [],
        "keys_begun": [],
        "keys_ended": [],
        "trigger_facts": [],
        "trigger_under": "generic",
        "action_facts": [],
        "transaction_facts": [],
        "transaction_under": "generic",
        "call": "nothing",
    })
}

/// `body` with the part `part` set to `value`.
fn with(mut body: Value, part: &str, value: Value) -> Result<Value, String> {
    let _earlier = body.as_object_mut().ok_or_else(|| String::from("a body is an object"))?.insert(String::from(part), value);
    Ok(body)
}

/// The first deploy declares the file's kind in the project and moves the sandbox wall to it by its own act: both hold the kind at
/// version 1, and the run ends with nothing left to sign.
#[test]
fn correct_a_first_deploy_declares_in_the_project_and_moves_the_sandbox_wall() -> Result<(), String> {
    let product = Product::made()?;
    let answers = product.deployer().run(&first())?;
    let last = answers.last().ok_or_else(|| String::from("no answer"))?;
    if !last.done() || last.refused().is_some() || !last.next().is_empty() {
        return Err(format!("the deploy did not finish: {answers:?}"));
    }
    let applied: usize = answers.iter().map(|answer| answer.applied().len()).sum();
    // The project's facts, its kind and the wall's facts, then the wall's move.
    if applied != 4 {
        return Err(format!("want 4 applied acts, got {applied}: {answers:?}"));
    }
    let want = vec![(String::from("Note"), 1)];
    if versions(&product.project, &product.server)? != want || versions(&product.sandbox, &product.server)? != want {
        return Err(format!("want Note version 1 in the project and the wall, got {:?} and {:?}", versions(&product.project, &product.server)?, versions(&product.sandbox, &product.server)?));
    }
    Ok(())
}

/// The same file again has nothing left to sign: the plan is read from the records, not from what was said.
#[test]
fn correct_the_same_file_again_applies_nothing() -> Result<(), String> {
    let product = Product::made()?;
    let _first = product.deployer().run(&first())?;
    let again = product.deployer().run(&first())?;
    match again.as_slice() {
        [answer] if answer.done() && answer.applied().is_empty() && answer.next().is_empty() => Ok(()),
        other => Err(format!("want one answer, done, nothing applied, got {other:?}")),
    }
}

/// A changed file declares the next version in the project and moves the wall to it: version 2 in both, the version 1 act still in the record.
#[test]
fn correct_a_changed_file_declares_version_two_and_moves_the_wall() -> Result<(), String> {
    let product = Product::made()?;
    let _first = product.deployer().run(&first())?;
    let grown = file(&[note(r#"[{"from": "draft", "to": "published"}, {"from": "published", "to": "draft"}, {"from": "published", "to": "archived"}]"#, vec![fact("subtitle", false, false, &text_limits(&json!("any")))])]);
    let answers = product.deployer().run(&grown)?;
    let last = answers.last().ok_or_else(|| String::from("no answer"))?;
    let want = vec![(String::from("Note"), 2)];
    if !last.done() || versions(&product.project, &product.server)? != want || versions(&product.sandbox, &product.server)? != want {
        return Err(format!("want Note version 2 in the project and the wall, got {answers:?}"));
    }
    Ok(())
}

/// The move waits for the sealer: the acts that declare are applied, no move is asked for, and the kind is named as waiting; once the
/// chain is signed the move is the one step left.
#[test]
fn correct_a_move_waits_for_the_sealer_to_sign_the_declaring_act() -> Result<(), String> {
    let product = Product::made()?;
    let deployer = product.deployer();
    let text = first();
    let planned = deployer.call(&text, &[])?.deployed()?;
    let compiled = contract::definitions::Definitions::parse(&text).map_err(shown)?.compile(&Names::of(product.project.wall), &text).map_err(shown)?;
    let signers = |wall: Uuid| if wall == product.project.wall { product.project.signer() } else { product.sandbox.signer() }.map_err(|_unsigned| contract::refusal::Refusal::StepUnknown);
    let acts = planned.signed(&compiled, signers).map_err(shown)?;
    let declared = deployer.call(&text, &acts)?.deployed()?;
    if declared.applied().len() != 3 || declared.sealing() != ["Note"] || !declared.next().is_empty() || declared.done() {
        return Err(format!("want 3 applied acts, the kind waiting for the sealer and nothing to sign, got {declared:?}"));
    }
    let _signed = product.server.seal(product.project.wall, Environment::Live)?;
    let ready = deployer.call(&text, &[])?.deployed()?;
    match ready.next() {
        [step] if step.act().map_err(shown)? == serve::deploy::Act::Move && ready.sealing().is_empty() => Ok(()),
        other => Err(format!("want one move step, got {other:?}")),
    }
}

/// A move that units break is refused with the engine's own code and every unit that breaks it, in the order of their ids.
#[test]
fn correct_a_move_refused_names_every_unit_that_breaks_it() -> Result<(), String> {
    let product = Product::made()?;
    let _first = product.deployer().run(&first())?;
    let project = product.project.wall;
    let started: Vec<Value> = ["first note", "second note", "third note"]
        .iter()
        .map(|title| Ok(json!({"kind": "Note", "version": 1, "facts": [stated(project, "status", "draft")?, stated(project, "title", title)?]})))
        .collect::<Result<_, String>>()?;
    let made = product.sandbox.act_body(&product.server, &with(body("starts three notes"), "starts", Value::Array(started))?, Operation::Start)?;
    let units = made.units()?;
    if units.len() != 3 {
        return Err(format!("want 3 units, got {made:?}"));
    }
    let changes: Vec<Value> = units.iter().map(|unit| Ok(json!({"target": {"unit": unit.to_string()}, "facts": [stated(project, "status", "published")?]}))).collect::<Result<_, String>>()?;
    let _published = product.sandbox.act_body(&product.server, &with(body("publishes them"), "changes", Value::Array(changes))?, Operation::State)?.applied("the notes published")?;
    // The third version has no step to or from published: a note in published breaks it.
    let breaking = file(&[note(r#"[{"from": "draft", "to": "archived"}]"#, Vec::new())]);
    let answers = product.deployer().run(&breaking)?;
    let last = answers.last().ok_or_else(|| String::from("no answer"))?;
    let refused = last.refused().ok_or_else(|| format!("want a refused move, got {answers:?}"))?;
    let named: BTreeSet<String> = refused.units().iter().cloned().collect();
    let want: BTreeSet<String> = units.iter().map(Uuid::to_string).collect();
    if refused.code() != MOVE_BREAKS_UNIT || named != want || refused.units().len() != 3 {
        return Err(format!("want {MOVE_BREAKS_UNIT} naming {want:?}, got {refused:?}"));
    }
    if versions(&product.sandbox, &product.server)? != vec![(String::from("Note"), 1)] {
        return Err(String::from("the refused move changed the wall's version"));
    }
    // The wall stays at version 1: the next call plans the same move again.
    let again = product.deployer().call(&breaking, &[])?.deployed()?;
    if again.next().len() != 1 || again.done() {
        return Err(format!("want the move planned again, got {again:?}"));
    }
    Ok(())
}

/// A body act sent twice under one custom key is answered once: the second send names the first transaction and writes nothing; another
/// body under the same key is refused JG413.
#[test]
fn correct_a_body_act_retried_under_one_custom_key_answers_its_recorded_outcome() -> Result<(), String> {
    let product = Product::made()?;
    let _first = product.deployer().run(&first())?;
    let project = product.project.wall;
    let started = json!({"kind": "Note", "version": 1, "facts": [stated(project, "status", "draft")?, stated(project, "title", "first note")?]});
    let ask = with(body("starts a note"), "starts", Value::Array(vec![started]))?;
    let first_reply = product.sandbox.act_body_with_key(&product.server, &ask, Operation::Start, Custom::Key(String::from("note-once")))?;
    let first_transaction = first_reply.applied("the note started")?;
    let again = product.sandbox.act_body_with_key(&product.server, &ask, Operation::Start, Custom::Key(String::from("note-once")))?;
    let repeated = again.applied("the retry answered the recorded outcome")?;
    if first_transaction != repeated {
        return Err(format!("want transaction {first_transaction}, got {repeated}: {again:?}"));
    }
    let other = json!({"kind": "Note", "version": 1, "facts": [stated(project, "status", "draft")?, stated(project, "title", "second note")?]});
    let conflict = product.sandbox.act_body_with_key(&product.server, &with(body("starts another note"), "starts", Value::Array(vec![other]))?, Operation::Start, Custom::Key(String::from("note-once")))?;
    conflict.refused(409, "JG413", "another ask under the same key")
}

/// A wall of another environment than the one named is refused JG1517; a word that is no environment, JG1533.
#[test]
fn isolated_a_wall_of_another_environment_and_an_unknown_target_are_refused() -> Result<(), String> {
    let product = Product::made()?;
    let production = Deployer { server: &product.server, project: &product.project, wall: &product.sandbox, target: Target::Production };
    production.call(&first(), &[])?.refused(409, "JG1517", "the sandbox wall named as production")?;
    let proof = |wall: &Wall| -> Result<_, String> { wall.proof(Deploy::asked(wall.wall, Target::Sandbox).map_err(shown)?) };
    let mut request = Deploy::request(&first(), Target::Sandbox, product.sandbox.wall, &proof(&product.project)?, &proof(&product.sandbox)?, &[]).map_err(shown)?;
    let _earlier = request.as_object_mut().ok_or_else(|| String::from("an object"))?.insert(String::from("environment"), json!("staging"));
    product.server.send("POST", &format!("/v1/walls/{}/deploy", product.project.wall), None, Some(&request))?.refused(400, "JG1533", "a deploy to staging")
}

/// A proof signed by another secret is refused JG411, a wall's key's proof for the project's path JG405, and an act for a third wall JG1534.
#[test]
fn enforced_a_forged_proof_a_proof_of_another_wall_and_a_foreign_act_are_refused() -> Result<(), String> {
    let product = Product::made()?;
    let hash = |wall: &Wall| Deploy::asked(wall.wall, Target::Sandbox).map_err(shown);
    let path = format!("/v1/walls/{}/deploy", product.project.wall);
    let forged = Deploy::request(&first(), Target::Sandbox, product.sandbox.wall, &product.project.forged(hash(&product.project)?)?, &product.sandbox.proof(hash(&product.sandbox)?)?, &[]).map_err(shown)?;
    product.server.send("POST", &path, None, Some(&forged))?.refused(403, "JG411", "a project proof signed with another secret")?;
    let swapped = Deploy::request(&first(), Target::Sandbox, product.sandbox.wall, &product.sandbox.proof(hash(&product.sandbox)?)?, &product.sandbox.proof(hash(&product.sandbox)?)?, &[]).map_err(shown)?;
    product.server.send("POST", &path, None, Some(&swapped))?.refused(403, "JG405", "the sandbox wall's proof as the project's")?;
    let third = Wall::found(&product.server, Environment::Sandbox)?;
    let declaring = engine::command::DeclaringCommand::new(third.signer()?, String::from("an act of no deploy")).map_err(shown)?.declaring(engine::command::Declare::Measure(base::id::issue()));
    let foreign = vec![(third.wall, engine::command::Command::from(declaring))];
    product.deployer().call(&first(), &foreign)?.refused(400, "JG1534", "an act for a third wall")
}

/// An act signed by another key than its wall's is refused as an act is: the deploy proves it against the wall's keys, and nothing of it is
/// applied.
#[test]
fn enforced_an_act_of_the_deploy_signed_by_the_wrong_wall_is_unproven() -> Result<(), String> {
    let product = Product::made()?;
    let text = first();
    let planned = product.deployer().call(&text, &[])?.deployed()?;
    let compiled = contract::definitions::Definitions::parse(&text).map_err(shown)?.compile(&Names::of(product.project.wall), &text).map_err(shown)?;
    // Every step signed by the sandbox wall's key, though the first is for the project.
    let wrong = planned.signed(&compiled, |_wall| product.sandbox.signer().map_err(|_unsigned| contract::refusal::Refusal::StepUnknown)).map_err(shown)?;
    let reply = product.deployer().call(&text, &wrong)?;
    if reply.status != 403 {
        return Err(format!("want an act of the wrong wall refused 403, got {reply:?}"));
    }
    if versions(&product.project, &product.server)?.is_empty() { Ok(()) } else { Err(String::from("an act signed by the wrong key was applied")) }
}

/// A file the parser refuses is refused with its code, the line and the field, and no act of the call is applied.
#[test]
fn correct_a_file_that_is_refused_names_its_code_line_and_field() -> Result<(), String> {
    let product = Product::made()?;
    let mut kind = Kind::note("Note");
    kind.state = String::from("phase");
    let text = file(&[kind]);
    let reply = product.deployer().call(&text, &[])?;
    reply.refused(400, "JG1546", "a state that is no listed fact")?;
    let line = reply.body.get("line").and_then(Value::as_u64);
    let field = reply.body.get("field").and_then(Value::as_str);
    if line.is_none() || field != Some("kinds.Note.state") || reply.body.get("says").is_none() {
        return Err(format!("want the line, the field and the words, got {reply:?}"));
    }
    product.deployer().call("{", &[])?.refused(400, "JG1540", "a text that is not JSON")
}

/// A fact the wall declares with other limits is refused JG1551: a declaration is never changed.
#[test]
fn correct_a_fact_declared_with_other_limits_is_refused_never_changed() -> Result<(), String> {
    let product = Product::made()?;
    let price = |most: i64| fact("price", false, false, &json!({"type": "amount", "least": 0, "most": most}));
    let _first = product.deployer().run(&file(&[note(r#"[{"from": "draft", "to": "published"}]"#, vec![price(100)])]))?;
    let changed = file(&[note(r#"[{"from": "draft", "to": "published"}]"#, vec![price(200)])]);
    product.deployer().call(&changed, &[])?.refused(400, "JG1551", "a fact declared with other limits")
}

/// The contract names the deploy route with its body and its answer, each the schema of its type.
#[test]
fn compatible_the_contract_shows_the_deploy_route_and_its_types() -> Result<(), String> {
    let server = Server::start()?;
    let contract: Reply = server.send("GET", "/v1/contract", None, None)?;
    let routes = contract.body.get("routes").and_then(Value::as_array).ok_or_else(|| String::from("no routes"))?;
    let named: Vec<&Value> = routes.iter().filter(|route| route.get("path").and_then(Value::as_str) == Some("/v1/walls/{wall}/deploy")).collect();
    match named.as_slice() {
        [route] if route.get("method").and_then(Value::as_str) == Some("POST") && route.get("body") == Some(&serve::deploy::DeployBody::schema()) && route.get("answer") == Some(&DeployAnswer::schema()) => Ok(()),
        other => Err(format!("the deploy route in the contract: want one POST with its body and answer, got {other:?}")),
    }
}

/// A deploy's proof signs the deploy's own hash: a read's proof of the same wall is no deploy's.
#[test]
fn enforced_a_proof_of_a_read_is_no_proof_of_a_deploy() -> Result<(), String> {
    let product = Product::made()?;
    let read = |wall: &Wall| wall.proof(Asked::Kinds.hash(wall.wall).map_err(shown)?);
    let request = Deploy::request(&first(), Target::Sandbox, product.sandbox.wall, &read(&product.project)?, &read(&product.sandbox)?, &[]).map_err(shown)?;
    product.server.send("POST", &format!("/v1/walls/{}/deploy", product.project.wall), None, Some(&request))?.refused(403, "JG411", "a read's proof as a deploy's")
}

/// A file that names an Operation kind and the Trigger that calls it, the trigger written before the operation: the deploy must compile
/// and declare the operation first, and the trigger's call pins to the operation's version.
const WIRED: &str = r#"{
  "kinds": [
    {
      "name": "Invoice",
      "atom": "entity",
      "access": "open",
      "state": "status",
      "first": "draft",
      "steps": [],
      "facts": [
        {"name": "status", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 8, "format": ["letter"], "choices": "any"}},
        {"name": "amount", "sensitive": false, "required": false, "limits": {"type": "amount", "least": 0, "most": 1000000}},
        {"name": "balance", "sensitive": false, "required": false, "limits": {"type": "amount", "least": 0, "most": 1000000}}
      ]
    },
    {
      "name": "Settle",
      "atom": "trigger",
      "access": "closed",
      "state": "",
      "first": "",
      "steps": [],
      "facts": [],
      "trigger": {
        "name": "Settle",
        "origin": {"type": "reacting", "follows": "Invoice", "calls": {"operation": "SettleOp", "target": "balance", "stated": "amount", "sources": [{"parameter": "amount", "fact": "amount"}]}},
        "facts": []
      }
    },
    {
      "name": "SettleOp",
      "atom": "operation",
      "access": "open",
      "state": "status",
      "first": "draft",
      "steps": [],
      "facts": [],
      "operation": {
        "name": "SettleOp",
        "grant": "state",
        "parameters": [
          {"name": "amount", "type": "amount"},
          {"name": "invoice", "type": {"unit": "Invoice"}}
        ],
        "steps": [
          {"state": {"unit": "invoice", "facts": [{"fact": "amount", "parameter": "amount"}]}}
        ],
        "attributes": [{"name": "amount", "sensitive": false}]
      }
    }
  ]
}"#;

/// The deploy compiles and declares the Operation kind before the Trigger kind that calls it, though the file writes the trigger first,
/// and the trigger's call is pinned to the operation's deployed version.
#[test]
fn correct_a_deploy_declares_the_operation_before_the_trigger_and_pins_the_call_to_its_version() -> Result<(), String> {
    let product = Product::made()?;
    let planned = product.deployer().call(WIRED, &[])?.deployed()?;
    let mut operation: Option<(usize, i64)> = None;
    let mut trigger: Option<(usize, &serve::deploy::StepAnswer)> = None;
    for (at, step) in planned.next().iter().enumerate() {
        if step.act().map_err(shown)? == serve::deploy::Act::DeclareKind {
            if step.kind() == "SettleOp" {
                operation = Some((at, step.version()));
            } else if step.kind() == "Settle" {
                trigger = Some((at, step));
            }
        }
    }
    let (operation_at, operation_version) = operation.ok_or_else(|| format!("no operation declare step: {planned:?}"))?;
    let (trigger_at, trigger_step) = trigger.ok_or_else(|| format!("no trigger declare step: {planned:?}"))?;
    if operation_at >= trigger_at {
        return Err(format!("the trigger is declared before its operation: {planned:?}"));
    }
    let body = contract::wire::bytes(trigger_step.body()).map_err(shown)?;
    let made = <Trigger as Body>::get(&mut body.as_slice()).map_err(shown)?;
    match made.origin() {
        Origin::Reacting { calls, .. } if calls.operation() == "SettleOp" && calls.version() == operation_version => Ok(()),
        other @ (Origin::Signed | Origin::Scheduled { .. } | Origin::Reacting { .. }) => Err(format!("the call is not pinned to SettleOp version {operation_version}: {other:?}")),
    }
}

/// A trigger that calls an Operation kind no file declares and the project holds no version of is refused JG1590, on the line of the
/// call and the field it names: the deploy has nothing to pin the call to.
#[test]
fn correct_a_deploy_refuses_a_trigger_that_calls_an_operation_no_version_of() -> Result<(), String> {
    let product = Product::made()?;
    let text = WIRED.replace("\"operation\": \"SettleOp\"", "\"operation\": \"Refund\"");
    let reply = product.deployer().call(&text, &[])?;
    reply.refused(400, "JG1590", "a trigger that calls an operation no file declares")?;
    let field = reply.body.get("field").and_then(Value::as_str);
    let line = reply.body.get("line").and_then(Value::as_u64);
    if field != Some("kinds.Settle.operation") || line.is_none() {
        return Err(format!("want the line and kinds.Settle.operation, got {reply:?}"));
    }
    Ok(())
}

/// A file of an Invoice entity kind and a signed Trigger kind, the trigger written first.
const SIGNED: &str = r#"{
  "kinds": [
    {
      "name": "Approve",
      "atom": "trigger",
      "access": "closed",
      "state": "",
      "first": "",
      "steps": [],
      "facts": [],
      "trigger": {"name": "Approve", "origin": {"type": "signed"}, "facts": []}
    },
    {
      "name": "Invoice",
      "atom": "entity",
      "access": "open",
      "state": "status",
      "first": "draft",
      "steps": [],
      "facts": [
        {"name": "status", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 8, "format": ["letter"], "choices": "any"}}
      ]
    }
  ]
}"#;

/// The deploy of `text` run until nothing is left to sign or an act is refused, as `Deployer::run` runs it, the trigger's calls pinned
/// to the versions `pinned` gives (`Definitions::compile_with`, as the deploy route compiles them): every answer in order.
fn driven(product: &Product, text: &str, pinned: &std::collections::BTreeMap<String, i64>) -> Result<Vec<DeployAnswer>, String> {
    let compiled = contract::definitions::Definitions::parse(text).map_err(shown)?.compile_with(&Names::of(product.project.wall), text, pinned).map_err(shown)?;
    let deployer = product.deployer();
    let signers = |wall: Uuid| if wall == product.project.wall { product.project.signer() } else { product.sandbox.signer() }.map_err(|_unsigned| contract::refusal::Refusal::StepUnknown);
    let mut answers = Vec::new();
    let mut acts: Vec<(Uuid, engine::command::Command)> = Vec::new();
    for _round in 0..8 {
        let answer = deployer.call(text, &acts)?.deployed()?;
        let _signed = product.server.seal(product.project.wall, Environment::Live)?;
        let finished = answer.done() || answer.refused().is_some();
        acts = if finished { Vec::new() } else { answer.signed(&compiled, signers).map_err(shown)? };
        answers.push(answer);
        if finished {
            return Ok(answers);
        }
    }
    Err(format!("the deploy did not finish in 8 calls: {answers:?}"))
}

/// A developer's signed Trigger kind deploys as the other kinds do (founder, 2026-12-15: "Trigger: A"; design.md 4.7): the project
/// declares it, the sandbox wall moves to it by its own act, no act is refused (no JG1549, no JG1296), and both walls hold it at
/// version 1 beside the entity kind.
#[test]
fn correct_a_signed_trigger_kind_is_declared_in_the_project_and_the_wall_moves_to_it() -> Result<(), String> {
    let product = Product::made()?;
    let answers = product.deployer().run(SIGNED)?;
    let last = answers.last().ok_or_else(|| String::from("no answer"))?;
    if !last.done() || last.refused().is_some() || !last.next().is_empty() {
        return Err(format!("the deploy did not finish: {answers:?}"));
    }
    let want: BTreeSet<(String, i64)> = [(String::from("Approve"), 1), (String::from("Invoice"), 1)].into_iter().collect();
    let in_project: BTreeSet<(String, i64)> = versions(&product.project, &product.server)?.into_iter().collect();
    let in_wall: BTreeSet<(String, i64)> = versions(&product.sandbox, &product.server)?.into_iter().collect();
    if in_project != want || in_wall != want {
        return Err(format!("want Approve and Invoice at version 1 in the project and the wall, got {in_project:?} and {in_wall:?}"));
    }
    Ok(())
}

/// The kinds are declared and moved to with every Operation kind first and every Trigger kind last, whatever order the file writes
/// them in, so a wall's move to a trigger kind is judged when the kind it follows and the operation it calls are in force there.
#[test]
fn correct_the_deploy_order_puts_operations_first_and_triggers_last() -> Result<(), String> {
    let mut file: Value = serde_json::from_str(WIRED).map_err(shown)?;
    let kinds = file.get_mut("kinds").and_then(Value::as_array_mut).ok_or_else(|| String::from("WIRED has no kinds"))?;
    kinds.reverse();
    let text = serde_json::to_string(&file).map_err(shown)?;
    let names = Names::of(base::id::issue());
    let pinned: std::collections::BTreeMap<String, i64> = [(String::from("SettleOp"), 1)].into_iter().collect();
    let compiled = contract::definitions::Definitions::parse(&text).map_err(shown)?.compile_with(&names, &text, &pinned).map_err(shown)?;
    let order: Vec<&str> = compiled.in_deploy_order().map(contract::definitions::Declared::name).collect();
    if order == ["SettleOp", "Invoice", "Settle"] { Ok(()) } else { Err(format!("want SettleOp, Invoice, Settle, got {order:?}")) }
}

/// A caused (reacting) Trigger kind is a definition only in the project, which declares it, and is judged on the wall that moves to
/// it: a sandbox wall whose founding act started no automation agent refuses the move with NoAutomationAgent (JG1411), the engine's
/// own code, and holds the entity and the operation kind moved before it, never the trigger kind.
#[test]
fn enforced_a_move_to_a_caused_trigger_kind_on_a_wall_with_no_automation_agent_is_refused_jg1411() -> Result<(), String> {
    let product = Product::made()?;
    let pinned: std::collections::BTreeMap<String, i64> = [(String::from("SettleOp"), 1)].into_iter().collect();
    let answers = driven(&product, WIRED, &pinned)?;
    let last = answers.last().ok_or_else(|| String::from("no answer"))?;
    match last.refused() {
        Some(refused) if refused.code() == "JG1411" => {}
        other => return Err(format!("want the move refused JG1411, got {other:?} in {answers:?}")),
    }
    let in_project: BTreeSet<(String, i64)> = versions(&product.project, &product.server)?.into_iter().collect();
    let in_wall: BTreeSet<(String, i64)> = versions(&product.sandbox, &product.server)?.into_iter().collect();
    if !in_project.contains(&(String::from("Settle"), 1)) || in_wall.contains(&(String::from("Settle"), 1)) {
        return Err(format!("want Settle declared in the project and not in the wall, got {in_project:?} and {in_wall:?}"));
    }
    Ok(())
}
