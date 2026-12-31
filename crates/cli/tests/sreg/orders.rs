//! `sreg projects` and `sreg keys`: each verb's one route of the console, as `crates/cli/src/console/mod.rs` states it.

use crate::scripted::{Says, Scripted, User};
use crate::signs_in::{carries_the_session, session_at};
use serde_json::{Value, json};
use support::failure::{Failure, same};

/// A project's id.
const PROJECT: &str = "01950000-0000-7000-8000-000000000001";
/// A key's id.
const KEY: &str = "01950000-0000-7000-8000-000000000002";
/// The secret of the key the scripted console makes.
const SECRET: &str = "sreg_secret_scripted";

/// One verb: its arguments, the console's answer to it, and the line and the body it must ask.
struct Verb {
    args: Vec<&'static str>,
    answer: Value,
    line: String,
    body: Option<Value>,
}

/// The console's word that an order needs the person's authenticator code.
fn needs_code() -> Says {
    Says::whole(400, json!({"error": "second_factor_required", "says": "Enter the code from your authenticator app.", "next": "Send the order again with the code."}))
}

/// Each verb asks its one route with the session and prints what the console answered.
#[test]
fn correct_each_verb_asks_its_route_and_prints_its_answer() -> Result<(), Failure> {
    let kept = json!({"key": KEY, "name": "Shop server", "key_name": "sreg_key_test_a", "environment": "sandbox", "began": 5_i64, "ended": null});
    let ended = json!({"key": KEY, "name": "Shop server", "key_name": "sreg_key_test_a", "environment": "sandbox", "began": 5_i64, "ended": 9_i64});
    let made = json!({"key": KEY, "name": "Shop server", "key_name": "sreg_key_test_a", "environment": "sandbox", "secret": SECRET});
    let verbs = [
        Verb { args: vec!["projects", "list"], answer: json!({"projects": [{"id": PROJECT, "name": "Notes"}], "total": 1_i64}), line: String::from("GET /api/cli/projects HTTP/1.1"), body: None },
        Verb { args: vec!["projects", "create", "--name", "Notes"], answer: json!({"id": PROJECT, "name": "Notes"}), line: String::from("POST /api/cli/projects HTTP/1.1"), body: Some(json!({"name": "Notes"})) },
        Verb {
            args: vec!["projects", "create", "--size", "Medium", "--name", "Notes", "--description", "a shop"],
            answer: json!({"id": PROJECT, "name": "Notes"}),
            line: String::from("POST /api/cli/projects HTTP/1.1"),
            body: Some(json!({"name": "Notes", "description": "a shop", "size": "Medium"})),
        },
        Verb { args: vec!["keys", "list", "--project", PROJECT], answer: json!({"project": PROJECT, "keys": [kept]}), line: format!("GET /api/cli/projects/{PROJECT}/keys HTTP/1.1"), body: None },
        Verb { args: vec!["keys", "create", "--project", PROJECT, "--env", "sandbox"], answer: made, line: format!("POST /api/cli/projects/{PROJECT}/keys HTTP/1.1"), body: Some(json!({"environment": "sandbox"})) },
        Verb { args: vec!["keys", "end", "--project", PROJECT, "--id", KEY], answer: ended, line: format!("POST /api/cli/projects/{PROJECT}/keys/{KEY}/end HTTP/1.1"), body: Some(json!({})) },
    ];
    for verb in verbs {
        let user = User::new()?;
        let console = Scripted::of(vec![Says::whole(200, verb.answer.clone())])?;
        session_at(&user, &console)?;
        same("the answer printed", &user.run(&verb.args)?.json()?, &verb.answer).map_err(|why| why.within(&verb.args))?;
        let heard = console.heard()?;
        let [asked] = heard.as_slice() else { return Err(Failure::missing("one request", &heard).within(&verb.args)) };
        same("the route asked", asked.line.as_str(), verb.line.as_str())?;
        carries_the_session(asked)?;
        match verb.body {
            Some(body) => same("the body sent", &asked.json()?, &body)?,
            None => same("the body sent", asked.body.as_str(), "")?,
        }
    }
    Ok(())
}

/// An order the console wants an authenticator code for is sent again with the code the person types, once; the secret it makes is
/// printed once, on stdout alone.
#[test]
fn enforced_a_second_factor_is_asked_for_and_sent_once() -> Result<(), Failure> {
    let user = User::new()?;
    let made = json!({"key": KEY, "name": "Shop server", "key_name": "sreg_key_prod_a", "environment": "production", "secret": SECRET});
    let console = Scripted::of(vec![needs_code(), Says::whole(200, made.clone())])?;
    session_at(&user, &console)?;
    let ran = user.runs(&["keys", "create", "--project", PROJECT, "--env", "production"], &[], "123456\n")?;
    same("the key made", &ran.json()?, &made)?;
    same("the times the secret is printed", &(ran.out.matches(SECRET).count(), ran.err.matches(SECRET).count()), &(1, 0))?;
    let heard = console.heard()?;
    let [first, second] = heard.as_slice() else { return Err(Failure::missing("two requests", &heard)) };
    same("the order without a code", &first.json()?, &json!({"environment": "production"}))?;
    same("the order with the code", &second.json()?, &json!({"environment": "production", "code": "123456"}))
}

/// A code the console refuses ends the order: it is never sent a third time.
#[test]
fn enforced_a_refused_code_is_not_tried_again() -> Result<(), Failure> {
    let user = User::new()?;
    let console = Scripted::of(vec![needs_code(), needs_code()])?;
    session_at(&user, &console)?;
    let message = user.runs(&["projects", "create", "--name", "Notes"], &[], "000000\n")?.failed("JG1609")?;
    if !message.contains("second_factor_required") {
        return Err(Failure::unequal("the console's own word", "second_factor_required", &message));
    }
    same("the requests of a refused order", &console.heard()?.len(), &2)
}

/// An answer that is not the route's is refused without a word of it, since it may hold a secret.
#[test]
fn privacy_an_answer_not_read_is_never_shown() -> Result<(), Failure> {
    let user = User::new()?;
    let console = Scripted::of(vec![Says::whole(200, json!({"secret": SECRET}))])?;
    session_at(&user, &console)?;
    let ran = user.run(&["keys", "create", "--project", PROJECT, "--env", "sandbox"])?;
    let _message = ran.failed("JG1608")?;
    let _asked = console.heard()?;
    if ran.shows(SECRET) { Err(Failure::unequal("the secrets of an answer not read", "none", &ran)) } else { Ok(()) }
}

/// Arguments of no verb, a verb's flag missing and an environment of no name ask nothing of the console.
#[test]
fn correct_arguments_of_no_verb_are_refused() -> Result<(), Failure> {
    let user = User::new()?;
    for args in [vec![], vec!["project"], vec!["projects"], vec!["projects", "create"], vec!["keys", "create", "--project", PROJECT], vec!["keys", "new", "--out", "f"], vec!["whoami", "--name", "x"], vec!["operator"], vec!["deploy"]] {
        let message = user.run(&args)?.failed("JG1600").map_err(|why| why.within(&args))?;
        if !message.starts_with("sreg login") || !message.contains(" | operator keys new --out F") {
            return Err(Failure::unequal("the usage", "every verb", &message).within(&args));
        }
    }
    let _message = user.run(&["keys", "create", "--project", PROJECT, "--env", "staging"])?.failed("JG1533")?;
    Ok(())
}

/// An operator's verbs run under `sreg operator` as `jowgik` runs them: the key file made holds the public half printed.
#[test]
fn correct_an_operators_verbs_are_reached_under_operator() -> Result<(), Failure> {
    let user = User::new()?;
    let file = user.home.join("operator.key").to_str().map(String::from).ok_or_else(|| Failure::missing("text in a key's path", &user.home))?;
    let made = user.run(&["operator", "keys", "new", "--out", &file])?.json()?;
    let held: Value = serde_json::from_str(&std::fs::read_to_string(&file)?)?;
    match (made.get("public"), held.get("public")) {
        (Some(printed), Some(kept)) => same("the public half", printed, kept),
        (Some(_) | None, None) | (None, Some(_)) => Err(Failure::missing("public half", &made)),
    }
}
