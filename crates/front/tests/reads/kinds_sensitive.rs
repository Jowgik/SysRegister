//! `GET /v1/walls/{wall}/kinds` of an environment wall that holds personal data. An act that states a sensitive fact is stored under an
//! envelope (`engine::command::Stored`), and the route reads every stored command of the wall for the names its declaring acts stated:
//! the answer is the same before and after such an act.

use crate::setup::{Ask, Client, NOTE, Server, body, text, with};
use action::operation::Operation;
use base::fact::FactType;
use base::id::{self, Uuid};
use contract::wire::Asked;
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use serde_json::{Value, json};
use support::failure::Failure;
use test_units::wall::widest;
use unit::access::Access;
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::Shelf;

/// A text fact declared for `attribute`, as a body declares it.
fn declared(attribute: Uuid) -> Value {
    json!({"fact": {"attribute": attribute.to_string(), "required": false, "limits": {"type": "text", "shortest": 1, "longest": 40, "format": ["letter", "space"], "choices": "any"}}})
}

/// The kinds of the wall of `client`, as the route answers them.
fn kinds(server: &Server, client: &Client, when: &str) -> Result<Value, Failure> {
    let shown = client.get(server, &Ask::of(client.wall, "kinds", Asked::Kinds, client.wall)?)?;
    Ok(shown.answered(when)?.clone())
}

/// The developer's report of 2026-12-28, issue 6: the kinds of an environment wall were refused JG201 once an act stated a sensitive fact.
#[test]
fn correct_the_kinds_of_an_environment_wall_are_read_after_an_act_states_a_sensitive_fact() -> Result<(), Failure> {
    let server = Server::start()?;
    let project = Client::found_project(&server)?;
    let (state, personal) = (id::issue(), id::issue());
    let note = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open).and_then(|kind| kind.with(personal, Sensitivity::Sensitive))?;
    let (_shelf, note) = Shelf::<Entity>::of(project.wall).declared(NOTE, note)?;
    let kind = json!([{"class": note.class().number(), "name": note.name(), "version": note.version(), "body": note.encoded()}]);
    let declaring = with(with(body("declares the note"), "declarations", json!([declared(state), declared(personal)]))?, "kinds_declared", kind)?;
    let _declared = project.act_body(&server, &declaring, &Operation::Declare)?.applied("the project's declaration of the note")?;
    project.seal(&server)?;
    let (agent, noted) = (project.declaring(&server, "Agent")?, project.declaring(&server, NOTE)?);
    let client = Client::found_under_project(&server, &project, agent)?;
    let attributes = with(body("declares the note's attributes"), "declarations", json!([declared(state), declared(personal)]))?;
    let _attributes = client.act_body(&server, &attributes, &Operation::Declare)?.applied("the wall's declaration of the attributes")?;
    let standing = [FactDeclaration::parse(&state.to_string(), &widest(&FactType::Text))?, FactDeclaration::parse(&personal.to_string(), &widest(&FactType::Text))?];
    let _moved = client.moved(&server, "moves to the note", &Carried::moved(project.wall, &note, noted, &standing)?)?;
    let before = kinds(&server, &client, "the kinds of a wall with no unit of the note")?;

    let stating = |attribute: Uuid, words: &str| json!({"attribute": attribute.to_string(), "value": text(words), "stance": "assert"});
    let start = |reason: &str, facts: Value| with(body(reason), "starts", json!([{"kind": NOTE, "version": 1_i64, "facts": facts}]));
    // An act with no personal value is stored as its own bytes, with no envelope.
    let plain = start("starts a note with no personal value", json!([stating(state, "open")]))?;
    let _plain = client.act_body(&server, &plain, &Operation::Start)?.applied("the start with no personal value")?;
    let after_plain = kinds(&server, &client, "the kinds after an act with no personal value")?;
    if after_plain != before {
        return Err(Failure::unequal("the kinds after an act with no personal value", &before, &after_plain));
    }
    // An act with a personal value is stored under the envelope.
    let private = start("starts a note with a personal value", json!([stating(state, "open"), stating(personal, "first words")]))?;
    let _private = client.act_body(&server, &private, &Operation::Start)?.applied("the start with a personal value")?;
    let after_private = kinds(&server, &client, "the kinds after an act with a personal value")?;
    if after_private != before {
        return Err(Failure::unequal("the kinds after an act with a personal value", &before, &after_private));
    }
    let _project = kinds(&server, &project, "the kinds of the project wall")?;
    Ok(())
}
