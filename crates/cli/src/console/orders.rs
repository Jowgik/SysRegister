//! Orders projects and keys of the console by this machine's session.

use crate::Failure;
use crate::args::chosen::Stated;
use crate::console::route::Route;
use crate::console::session::Session;
use crate::console::wire::{Keys, MadeKey, Project, ProjectKey, Projects};
use crate::http::Reply;
use crate::http::unanswered::Served;
use crate::terminal::Terminal;
use base::id::Uuid;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use serve::deploy::Target;
use std::io::{BufRead, Write};

/// The console's word for an order that needs the person's authenticator code.
const NEEDS_CODE: &str = "second_factor_required";
/// The field of an order that holds the code.
const CODE: &str = "code";

/// Whether the console answered that the order needs the person's authenticator code, before it made anything.
fn needs_code(reply: &Reply) -> bool {
    reply.status() != 200 && reply.body().get("error").and_then(Value::as_str) == Some(NEEDS_CODE)
}

/// The code the person types, asked for on `told` as a whole line, so whatever stderr says next starts a line of its own; empty when
/// stdin holds none, which the console refuses in its own words.
fn code(stdin: &mut impl BufRead, told: &mut impl Write) -> Result<String, Failure> {
    writeln!(told, "Code from your authenticator app:").and_then(|()| told.flush()).map_err(|untold| Failure::InputUnread(Terminal::Untold(untold.kind())))?;
    let mut line = String::new();
    let _read = stdin.read_line(&mut line).map_err(|unread| Failure::InputUnread(Terminal::Code(unread.kind())))?;
    Ok(line.trim().to_owned())
}

/// An order of a thing the console makes: sent as `body`, and once more with the person's code when the console asks for it.
fn ordered<T: DeserializeOwned>(route: &Route, mut body: Map<String, Value>, stdin: &mut impl BufRead, told: &mut impl Write) -> Result<T, Failure> {
    let session = Session::read()?;
    let first = session.asked(route, Some(&Value::Object(body.clone())))?;
    if !needs_code(&first) {
        return first.taken(Served::Console);
    }
    let _none = body.insert(String::from(CODE), Value::String(code(stdin, told)?));
    session.asked(route, Some(&Value::Object(body)))?.taken(Served::Console)
}

/// `projects list`: the projects the person reaches.
///
/// # Errors
/// `KeyFileUnread` when nobody is signed in; the console's refusals.
pub(crate) fn projects_list() -> Result<Value, Failure> {
    let found: Projects = Session::read()?.asked(&Route::Projects, None)?.taken(Served::Console)?;
    Ok(json!(found))
}

/// `projects create`: a project named `name`, with the description and the size the person states, as the console's form takes them.
///
/// # Errors
/// As `projects_list`.
pub(crate) fn projects_create(name: String, description: Stated, size: Stated, stdin: &mut impl BufRead, told: &mut impl Write) -> Result<Value, Failure> {
    let mut body = Map::new();
    let _name = body.insert(String::from("name"), Value::String(name));
    for (field, stated) in [("description", description), ("size", size)] {
        // A text not stated is left out of the order, as an empty field of the form is.
        if let Stated::Text(text) = stated {
            let _field = body.insert(String::from(field), Value::String(text));
        }
    }
    let made: Project = ordered(&Route::NewProject, body, stdin, told)?;
    Ok(json!(made))
}

/// `keys list`: the keys of `project`, standing and ended, with no secret.
///
/// # Errors
/// As `projects_list`.
pub(crate) fn keys_list(project: Uuid) -> Result<Value, Failure> {
    let found: Keys = Session::read()?.asked(&Route::Keys(project), None)?.taken(Served::Console)?;
    Ok(json!(found))
}

/// `keys create`: a new key of `project` in `environment`, its secret in this answer and no other.
///
/// # Errors
/// As `projects_list`.
pub(crate) fn keys_create(project: Uuid, environment: &Target, metadata: &[(&str, Stated)], stdin: &mut impl BufRead, told: &mut impl Write) -> Result<Value, Failure> {
    let mut body = Map::new();
    let _environment = body.insert(String::from("environment"), Value::String(String::from(environment.word())));
    for (field, stated) in metadata {
        if let Stated::Text(text) = stated {
            let _field = body.insert(String::from(*field), Value::String(text.clone()));
        }
    }
    let made: MadeKey = ordered(&Route::NewKey(project), body, stdin, told)?;
    Ok(json!(made))
}

/// `keys end`: the key `key` of `project` ended; ended again it answers the same.
///
/// # Errors
/// As `projects_list`.
pub(crate) fn keys_end(project: Uuid, key: Uuid) -> Result<Value, Failure> {
    let ended: ProjectKey = Session::read()?.asked(&Route::EndKey { project, key }, Some(&json!({})))?.taken(Served::Console)?;
    Ok(json!(ended))
}
