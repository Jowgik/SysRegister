//! `sreg deploy` against a scripted front: which routes it asks, by which path and header, and how a refused step is told.

use crate::scripted::{Says, Scripted, User};
use base::id::{self, Uuid};
use serde_json::{Value, json};
use serve::keys::Secret;
use support::failure::{Failure, same};
use zeroize::Zeroizing;

mod refused;

/// The code the scripted front refuses a move with.
const BREAKS: &str = "JG1259";

/// A developer's secret key and where the scripted front places it.
struct Placed {
    secret: Secret,
    product: Uuid,
    wall: Uuid,
}

impl Placed {
    fn new() -> Self {
        Self { secret: Secret::of(Zeroizing::new([7; 32]), id::issue(), id::issue(), id::issue()), product: id::issue(), wall: id::issue() }
    }

    /// The front's place answer for the key `key`, its environment's wall founded or not.
    fn place(&self, key: Uuid, founded: bool) -> Value {
        let mut answer = json!({
            "key": key.to_string(),
            "name": "Shop server",
            "key_name": "sreg_key_test_a",
            "environment": "sandbox",
            "origin": self.secret.origin().to_string(),
            "product": self.product.to_string(),
            "project": {"wall": self.secret.wall().to_string(), "agent": id::issue().to_string()},
        });
        if let (true, Some(fields)) = (founded, answer.as_object_mut()) {
            let _none = fields.insert(String::from("environment_wall"), json!({"wall": self.wall.to_string(), "agent": id::issue().to_string()}));
        }
        answer
    }

    /// The front's deploy answer: nothing applied and nothing left to sign, with the refusal of a move when `unit` names what breaks it.
    fn deployed(&self, unit: Option<Uuid>) -> Value {
        let mut answer = json!({
            "project": self.secret.wall().to_string(),
            "wall": self.wall.to_string(),
            "environment": "sandbox",
            "applied": [],
            "sealing": [],
            "next": [],
            "done": unit.is_none(),
        });
        if let (Some(unit), Some(fields)) = (unit, answer.as_object_mut()) {
            let refused = json!({"wall": self.wall.to_string(), "code": BREAKS, "says": "A unit breaks the version.", "next": "Change the unit.", "transaction": id::issue().to_string(), "units": [unit.to_string()], "suggestions": []});
            let _none = fields.insert(String::from("refused"), refused);
        }
        answer
    }
}

/// A definitions file of one entity kind: what is deployed of it is the scripted front's to say.
fn notes(user: &User) -> Result<String, Failure> {
    let status = json!({"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": {"only": ["draft", "published"]}});
    let kind = json!({
        "name": "Note", "atom": "entity", "access": "open", "state": "status", "first": "draft",
        "steps": [{"from": "draft", "to": "published"}],
        "facts": [{"name": "status", "sensitive": false, "required": true, "limits": status}],
    });
    user.file("sreg.definitions.json", &json!({"kinds": [kind]}).to_string())
}

/// The key's place is asked first, then the deploy goes to the project's wall under its product, the product's header with it, signed
/// by the key; the deprecated path is not asked. The key is read from the variable, or from the file named, and never printed.
#[test]
fn enforced_a_deploy_goes_by_the_products_path_with_its_header() -> Result<(), Failure> {
    let (user, placed) = (User::new()?, Placed::new());
    let (file, text) = (notes(&user)?, placed.secret.shown());
    let named = user.file("secret.txt", &format!("{}\n", text.as_str()))?;
    for from_file in [false, true] {
        let front = Scripted::of(vec![Says::whole(200, placed.place(placed.secret.key(), true)), Says::whole(200, placed.deployed(None))])?;
        let url = front.url();
        let ran = if from_file { user.run(&["deploy", &file, "--key-file", &named, "--front", &url])? } else { user.runs(&["deploy", &file], &[("SREG_SECRET_KEY", text.as_str()), ("SREG_URL", &url)], "")? };
        same("the deploy", &ran.json()?.get("done"), &Some(&json!(true)))?;
        if ran.shows(text.as_str()) {
            return Err(Failure::missing("silence about the secret", "a deploy's output"));
        }
        let heard = front.heard()?;
        let [place, deploy] = heard.as_slice() else { return Err(Failure::missing("two requests", &heard)) };
        same("where the key signs", place.line.as_str(), format!("GET /v1/keys/{}/place HTTP/1.1", placed.secret.key()).as_str())?;
        same("the deploy's route", deploy.line.as_str(), format!("POST /v1/products/{}/walls/{}/deploy HTTP/1.1", placed.product, placed.secret.wall()).as_str())?;
        same("the product's header", deploy.header("x-sreg-product").as_slice(), &[placed.product.to_string().as_str()])?;
        same("the host's header", deploy.header("host").as_slice(), &[url.trim_start_matches("http://")])?;
        for proof in ["project_proof", "wall_proof"] {
            same("the key a proof names", &deploy.json()?.get(proof).and_then(|held| held.get("key").cloned()), &Some(json!(placed.secret.key().to_string())))?;
        }
    }
    Ok(())
}

/// A step the engine refused ends the deploy with its code, its words and each unit it names.
#[test]
fn correct_a_refused_step_is_told_with_its_code_words_and_units() -> Result<(), Failure> {
    let (user, placed, unit) = (User::new()?, Placed::new(), id::issue());
    let front = Scripted::of(vec![Says::whole(200, placed.place(placed.secret.key(), true)), Says::whole(409, placed.deployed(Some(unit)))])?;
    let message = user.runs(&["deploy", &notes(&user)?, "--front", &front.url()], &[("SREG_SECRET_KEY", placed.secret.shown().as_str())], "")?.failed("JG1611")?;
    for told in [BREAKS, "A unit breaks the version.", "Change the unit.", &unit.to_string()] {
        if !message.contains(told) {
            return Err(Failure::missing("part of the refusal", &message).within(told));
        }
    }
    same("the requests of a refused deploy", &front.heard()?.len(), &2)
}

/// A key whose environment has no wall yet, and a place that is another key's, deploy nothing.
#[test]
fn enforced_a_place_not_founded_or_not_the_keys_deploys_nothing() -> Result<(), Failure> {
    let (user, placed) = (User::new()?, Placed::new());
    for (place, code) in [(placed.place(placed.secret.key(), false), "JG1605"), (placed.place(id::issue(), true), "JG1608")] {
        let front = Scripted::of(vec![Says::whole(200, place)])?;
        let _message = user.runs(&["deploy", &notes(&user)?, "--front", &front.url()], &[("SREG_SECRET_KEY", placed.secret.shown().as_str())], "")?.failed(code)?;
        same("the requests of a deploy with no place", &front.heard()?.len(), &1)?;
    }
    Ok(())
}

/// A deploy with no key, with a text that is no key, or with no front named asks nothing; no refusal shows the text.
#[test]
fn privacy_a_key_missing_or_unread_is_refused_and_not_shown() -> Result<(), Failure> {
    let (user, placed) = (User::new()?, Placed::new());
    let file = notes(&user)?;
    let (secret, front) = (placed.secret.shown(), "https://shop.example");
    let _no_key = user.run(&["deploy", &file, "--front", front])?.failed("JG1600")?;
    let _no_front = user.runs(&["deploy", &file], &[("SREG_SECRET_KEY", secret.as_str())], "")?.failed("JG1600")?;
    let _no_file = user.run(&["deploy", &file, "--front", front, "--key-file", "/nowhere/secret.txt"])?.failed("JG1601")?;
    let cut = "sreg_secret_c3VwZXJzZWNyZXQ";
    let ran = user.runs(&["deploy", &file, "--front", front], &[("SREG_SECRET_KEY", cut)], "")?;
    let _unread = ran.failed("JG1560")?;
    if ran.shows(cut) { Err(Failure::missing("silence about the text", "a refusal")) } else { Ok(()) }
}
