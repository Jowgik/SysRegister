//! The operation atom in the definitions file (design.md 4.1; founder, 2026-11-27: "ai coding agents must be able to build app based on
//! our sdks"): the file's operation read into typed values and compiled through the engine's own door, `Operation::declared`. Tests
//! use no assert macro (clippy.toml): each returns `Result<(), String>`.

use base::fact::{FactType, FactValue};
use base::id;
use contract::definitions::Fault;
use contract::names::Names;
use contract::operation_def::OperationFile;
use unit::operations::{Bound, Operation, ParameterType, Part};
use unit::records::Sensitivity;
use unit::refusal::Refusal;
use unit::shelf::{Body, Class};
use action::operation::Operation as Primitive;

/// A rename of an item to `status`, by a unit parameter, as a file writes it.
const RENAME: &str = r#"{
  "name": "Rename",
  "grant": "state",
  "parameters": [
    { "name": "note", "type": { "unit": "Note" } },
    { "name": "title", "type": "text" }
  ],
  "steps": [
    { "state": { "unit": "note", "facts": [ { "fact": "title", "parameter": "title" } ] } }
  ],
  "attributes": [ { "name": "title", "sensitive": false } ]
}"#;

fn read(text: &str) -> Result<OperationFile, String> {
    serde_json::from_str(text).map_err(|error| format!("{error}"))
}

fn compiled(text: &str, names: &Names) -> Result<(Class, Vec<u8>), String> {
    read(text)?.compile(names, text).map_err(|refused| format!("{} {} {}", refused.code(), refused.line(), refused.field()))
}

/// The file's body is the bytes the engine's door writes for the same operation made in Rust: no second maker.
#[test]
fn correct_the_file_makes_the_body_the_engines_door_makes() -> Result<(), String> {
    let names = Names::of(id::issue());
    let (class, bytes) = compiled(RENAME, &names)?;
    let title = names.attribute("title").map_err(|refused| format!("{refused:?}"))?;
    let step = Bound::state("note", &[(title, "title")]).map_err(|refusal| format!("{refusal:?}"))?;
    let by_hand = Operation::declared(&[("note", ParameterType::Unit("Note".into())), ("title", ParameterType::Fact(FactType::Text))], Primitive::State, vec![step], &[(title, Sensitivity::NotSensitive)])
        .map_err(|refusal| format!("{refusal:?}"))?;
    let mut expected = Vec::new();
    by_hand.put(&mut expected);
    if class != Class::Operation || bytes != expected {
        return Err(format!("class {class:?}; the file's {} bytes against the door's {}", bytes.len(), expected.len()));
    }
    Ok(())
}

/// The bytes read back are an operation that expands a call to the step's part, from the arguments alone.
#[test]
fn correct_the_body_read_back_expands_a_call() -> Result<(), String> {
    let names = Names::of(id::issue());
    let (_class, bytes) = compiled(RENAME, &names)?;
    let mut input = bytes.as_slice();
    let operation = Operation::get(&mut input).map_err(|refusal| format!("{refusal:?}"))?;
    let note = id::issue();
    let value = FactValue::text("Hello").map_err(|refusal| format!("{refusal:?}"))?;
    let parts = operation.call_with(&[("title", value.clone())], &[("note", note)]).map_err(|refusal| format!("{refusal:?}"))?;
    let title = names.attribute("title").map_err(|refused| format!("{refused:?}"))?;
    match parts.as_slice() {
        [Part::State { unit, facts }] if *unit == note && facts == &[(title, value)] => Ok(()),
        other => Err(format!("want one State part of the note stating title, got {other:?}")),
    }
}

/// The same file compiles to the same bytes every time, and the same file in another project to other attribute ids (deterministic).
#[test]
fn correct_the_same_file_is_the_same_bytes() -> Result<(), String> {
    let project = id::issue();
    let one = compiled(RENAME, &Names::of(project))?;
    let two = compiled(RENAME, &Names::of(project))?;
    let other = compiled(RENAME, &Names::of(id::issue()))?;
    if one == two && one != other { Ok(()) } else { Err(String::from("the bytes are not a function of the file and its project")) }
}

/// A step that starts a unit and a join of a named node, then a leave, compile through the door as one operation.
#[test]
fn correct_a_start_a_named_join_and_a_leave_compile() -> Result<(), String> {
    let text = r#"{
      "name": "Move",
      "grant": "leave",
      "parameters": [
        { "name": "who", "type": { "unit": "Person" } },
        { "name": "label", "type": "text" }
      ],
      "steps": [
        { "start": { "unit": "team", "kind": "Team", "facts": [ { "fact": "label", "parameter": "label" } ] } },
        { "join_named": { "node": "seat", "kind": "Seat", "first": "team", "others": ["who"], "facts": [ { "fact": "label", "parameter": "label" } ] } },
        { "leave": { "unit": "who", "node": "seat" } }
      ],
      "attributes": [ { "name": "label", "sensitive": true } ]
    }"#;
    let (class, bytes) = compiled(text, &Names::of(id::issue()))?;
    let mut input = bytes.as_slice();
    let operation = Operation::get(&mut input).map_err(|refusal| format!("{refusal:?}"))?;
    if class == Class::Operation && operation.steps().len() == 3 && operation.grant() == Primitive::Leave { Ok(()) } else { Err(format!("{class:?} {:?}", operation.steps())) }
}

/// A parameter no step reads is the kind unit's `ParameterUnused`, passed whole, on the kind's line and its steps field.
#[test]
fn correct_an_unused_parameter_is_the_kind_units_refusal() -> Result<(), String> {
    let text = RENAME.replace("{ \"name\": \"title\", \"type\": \"text\" }", "{ \"name\": \"title\", \"type\": \"text\" }, { \"name\": \"extra\", \"type\": \"number\" }");
    let file = read(&text)?;
    match file.compile(&Names::of(id::issue()), &text) {
        Err(refused) if refused.fault() == Fault::Kind(Refusal::ParameterUnused) && refused.field() == "kinds.Rename.steps" => Ok(()),
        other => Err(format!("want Kind(ParameterUnused) at kinds.Rename.steps, got {other:?}")),
    }
}

/// A grant the expansion does not call is `GrantNotInExpansion`.
#[test]
fn correct_a_grant_the_steps_do_not_call_is_refused() -> Result<(), String> {
    let text = RENAME.replace("\"grant\": \"state\"", "\"grant\": \"retract\"");
    match read(&text)?.compile(&Names::of(id::issue()), &text) {
        Err(refused) if refused.fault() == Fault::Kind(Refusal::GrantNotInExpansion) => Ok(()),
        other => Err(format!("want Kind(GrantNotInExpansion), got {other:?}")),
    }
}

/// A fact name that is not a fact name is `FactNameMalformed`, never guessed.
#[test]
fn correct_a_malformed_fact_name_is_refused() -> Result<(), String> {
    let text = RENAME.replace("\"name\": \"title\", \"sensitive\"", "\"name\": \"Title\", \"sensitive\"");
    match read(&text)?.compile(&Names::of(id::issue()), &text) {
        Err(refused) if refused.fault() == Fault::FactNameMalformed => Ok(()),
        other => Err(format!("want FactNameMalformed, got {other:?}")),
    }
}

/// A step that reads a parameter the kind does not declare is `ParameterUnknown`.
#[test]
fn correct_a_step_reading_an_undeclared_parameter_is_refused() -> Result<(), String> {
    let text = RENAME.replace("\"parameter\": \"title\"", "\"parameter\": \"heading\"");
    match read(&text)?.compile(&Names::of(id::issue()), &text) {
        Err(refused) if refused.fault() == Fault::Kind(Refusal::ParameterUnknown) => Ok(()),
        other => Err(format!("want Kind(ParameterUnknown), got {other:?}")),
    }
}

/// A field the file does not take, and a word the grant does not take, are not read at all.
#[test]
fn correct_an_unknown_field_or_grant_word_is_not_read() -> Result<(), String> {
    let extra = RENAME.replace("\"grant\": \"state\",", "\"grant\": \"state\", \"access\": \"open\",");
    let bad = RENAME.replace("\"grant\": \"state\"", "\"grant\": \"declare\"");
    match (read(&extra), read(&bad)) {
        (Err(_), Err(_)) => Ok(()),
        (first, second) => Err(format!("want both refused, got {:?} and {:?}", first.is_ok(), second.is_ok())),
    }
}
