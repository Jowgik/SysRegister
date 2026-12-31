//! The developer's signed JSON body over real HTTP (ADR 0004, ADR 0005 section 5; founder, 2026-11-25: "yes. do it"): the front is started by
//! each test on databases of its own on the Postgres `DATABASE_URL` names, a client founds a wall through the old form and then acts
//! through the new one: the body's exact text and the claim over its hash, which the front forwards unread and the engine's writer
//! proves and parses once. Every refusal is asserted by its exact code. The contract read back over HTTP equals the wire types. Tests use no
//! assert macro (clippy.toml): each returns `Result<(), Failure>`.

use action::operation::Operation;
use base::fact::FactType;
use base::id::{self, Uuid};
use engine::command::{Command, Founding, Starting, Written};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use support::database::Database;
use support::failure::Failure;
use test_units::wall::{STATE, active, widest};
use trigger::claim::{Claim, Named, Signer};
use trigger::key::{KeyNamed, OriginKey};
use unit::shelf::Version;

/// The front's binary, started on fresh databases; it is killed, then its databases dropped, when the test ends.
struct Server {
    child: Child,
    address: String,
    sealer_key: std::path::PathBuf,
    /// The secret the front's portal key is of: the portal's proof of a request is made with it (`support::project::Portal`).
    portal: Vec<u8>,
    _sandbox: Database,
    _live: Database,
    _keys: Database,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _killed = self.child.kill();
        let _waited = self.child.wait();
        let _removed = std::fs::remove_file(&self.sealer_key);
    }
}

/// One HTTP reply: its status and its JSON.
#[derive(Debug)]
struct Reply {
    status: u16,
    body: Value,
}

impl Reply {
    /// The reply must be an applied act: its transaction is returned.
    fn applied(&self, what: &str) -> Result<Uuid, Failure> {
        if self.status == 200 && self.body.get("outcome").and_then(Value::as_str) == Some("applied") {
            self.body.get("transaction").and_then(Value::as_str).ok_or_else(|| Failure::missing("transaction", self).within(what)).and_then(|text| Ok(id::parse(text)?))
        } else {
            Err(Failure::unequal("the outcome", "applied", self).within(what))
        }
    }

    /// The units an applied act made a version of.
    fn units(&self) -> Result<Vec<Uuid>, Failure> {
        let listed = self.body.get("units").and_then(Value::as_array).ok_or_else(|| Failure::missing("units", self))?;
        listed.iter().map(|each| each.as_str().ok_or_else(|| Failure::missing("text of a unit", self)).and_then(|text| Ok(id::parse(text)?))).collect()
    }

    /// The reply must have this status and this code.
    fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), Failure> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) {
            Ok(())
        } else {
            Err(Failure::unequal("the refusal", &(status, code), self).within(what))
        }
    }
}

/// The front's binary, built once by the workspace's own cargo in the profile this test was built in: the binary stays in the `front`
/// package, and this crate's tests speak to it over the wire.
fn front_binary() -> Result<std::path::PathBuf, Failure> {
    static BUILT: std::sync::OnceLock<Result<std::path::PathBuf, Failure>> = std::sync::OnceLock::new();
    let built = || {
        let mut build = std::process::Command::new(env!("CARGO"));
        let _args = build.args(["build", "--locked", "-p", "front", "--bins"]).current_dir(env!("CARGO_MANIFEST_DIR"));
        if !cfg!(debug_assertions) {
            let _release = build.arg("--release");
        }
        let status = build.status()?;
        if !status.success() {
            return Err(Failure::missing("built binary of the front", &status));
        }
        let exe = std::env::current_exe()?;
        let dir = exe.parent().and_then(std::path::Path::parent).ok_or_else(|| Failure::missing("target folder of the test binary", &exe))?;
        Ok(dir.join("sreg-front"))
    };
    match BUILT.get_or_init(built) {
        Ok(binary) => Ok(binary.clone()),
        Err(why) => Err(Failure::missing("built binary of the front", why)),
    }
}

impl Server {
    fn start() -> Result<Self, Failure> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-body-{}.key", id::issue()));
        let mut child = std::process::Command::new(front_binary()?)
            .envs(support::head_store(&sealer_key)?)
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", sandbox.url())
            .env("SREG_LIVE_URL", live.url())
            .env("SREG_KEYS_URL", keys.url())
            .env("SREG_PORTAL_KEY", contract::wire::base64(&portal_key.bytes()))
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let stdout = child.stdout.take().ok_or_else(|| Failure::missing("stdout", &child))?;
        let mut printed = String::new();
        let _read = BufReader::new(stdout).read_line(&mut printed)?;
        let address = printed.trim().strip_prefix("listening ").ok_or_else(|| Failure::missing("address the front listens on", &printed))?.to_owned();
        Ok(Self { child, address, sealer_key, portal, _sandbox: sandbox, _live: live, _keys: keys })
    }

    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, `body` as JSON.
    fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, Failure> {
        let mut stream = TcpStream::connect(&self.address)?;
        let sent = match body {
            Some(json) => json.to_string(),
            None => String::new(),
        };
        let mut request = format!("{method} {path} HTTP/1.1\r\nhost: front\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n", sent.len());
        if let Some(proof) = proof {
            let header = format!("jowgik-proof: {proof}\r\n");
            request.push_str(&header);
        }
        request.push_str("\r\n");
        request.push_str(&sent);
        stream.write_all(request.as_bytes())?;
        let mut reply = String::new();
        let _read = stream.read_to_string(&mut reply)?;
        let (head, text) = reply.split_once("\r\n\r\n").ok_or_else(|| Failure::missing("head", &reply))?;
        let status = head.split(' ').nth(1).ok_or_else(|| Failure::missing("status", head))?.parse::<u16>()?;
        Ok(Reply { status, body: serde_json::from_str(text).map_err(|why| Failure::from(why).within(text))? })
    }
}

/// The Agent kind a wall founded as its own project declares: its state and no other fact.
fn agent_kind(project: Uuid) -> Result<Version<unit::agent::Agent>, Failure> {
    let body = unit::agent::Agent::new(STATE, "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open)?;
    Ok(unit::shelf::Shelf::<unit::agent::Agent>::of(project).declared("Agent", body)?.1)
}

fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// A developer's side of a wall: its id, the origin and agent its keys belong to and the key it signs with.
struct Client {
    wall: Uuid,
    origin: Uuid,
    agent: Uuid,
    action: Uuid,
    key: Uuid,
    secret: Vec<u8>,
}

impl Client {
    fn origin_key(&self) -> Result<OriginKey, Failure> {
        Ok(OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, &self.secret)?)
    }

    fn signer(&self) -> Result<Signer, Failure> {
        let custom = format!("key-{}", id::issue());
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => id::issue(),
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        Ok(Signer::new(self.origin_key()?, named, trigger::claim::Custom::Key(custom))?)
    }

    /// A wall issued by the front in the sandbox and founded by this client's first key through the old form, as its own project.
    fn found(server: &Server) -> Result<Self, Failure> {
        let portal = support::project::Portal::of(&server.send("GET", "/v1/platform", None, None)?.body, &server.portal)?;
        let asked = json!({"environment": "sandbox"});
        let issued = server.send("POST", "/v1/walls", Some(&portal.proof("POST", "/v1/walls", Some(&asked))?), Some(&asked))?;
        let wall = id::parse(issued.body.get("wall").and_then(Value::as_str).ok_or_else(|| Failure::missing("wall", &issued))?)?;
        let first = Starting::of_version(&agent_kind(wall)?)?;
        let client = Self { wall, origin: id::issue(), agent: first.unit(), action: id::issue(), key: id::issue(), secret: secret() };
        let public = client.origin_key()?.public();
        let state = FactDeclaration::parse(&STATE.to_string(), &widest(&FactType::Text))?;
        let carried = Carried::declared(wall, &agent_kind(wall)?, [&state])?;
        let mut founding = Founding::new(client.signer()?, String::from("founds the wall"), first, &carried)?.declaring(state);
        for operation in engine::grant::operations() {
            founding = founding.granting(operation);
        }
        let command = Command::try_from(founding)?;
        let body = json!({
            "command": contract::wire::base64(&Command::encode(&command)?),
            "key": {"origin": client.origin.to_string(), "id": client.key.to_string(), "agent": client.agent.to_string(), "public": contract::wire::base64(&public.bytes())},
        });
        let target = format!("/v1/walls/{wall}/founding");
        let founded = server.send("POST", &target, Some(&portal.proof("POST", &target, Some(&body))?), Some(&body))?;
        let _transaction = founded.applied("the founding act")?;
        Ok(client)
    }

    /// The proof of a claim over `hash` naming the action of `operation`, signed by the client's key now.
    fn proof(&self, hash: [u8; 32], action: Uuid) -> Result<Value, Failure> {
        let key = self.origin_key()?;
        let made = id::issue();
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => made,
            Named::Agent => self.agent,
            Named::Action => action,
        };
        let received = Claim::new(&key, named, hash, trigger::claim::Custom::Absent)?.sign(&key)?;
        Ok(contract::wire::ProofBody::shown(&received))
    }

    /// An act in the developer's own form: `body`'s exact text, signed over its hash for `operation`, sent as it is.
    fn act_body(&self, server: &Server, body: &Value, operation: &Operation) -> Result<Reply, Failure> {
        let text = body.to_string();
        self.act_text(server, &text, &text, operation)
    }

    /// An act whose claim signs `signed` and whose sent body is `sent`: the two differ for a body changed after signing.
    fn act_text(&self, server: &Server, signed: &str, sent: &str, operation: &Operation) -> Result<Reply, Failure> {
        let hash = Written::hash_of(signed.as_bytes())?;
        let proof = self.proof(hash, operation.action()?)?;
        server.send("POST", &format!("/v1/walls/{}/acts", self.wall), None, Some(&json!({"body": sent, "hash": contract::wire::base64(&hash), "proof": proof})))
    }

    /// A read of the facts of `unit`.
    fn read(&self, server: &Server, unit: Uuid) -> Result<Reply, Failure> {
        let proof = self.proof(contract::wire::Asked::Facts.hash(unit)?, self.action)?;
        server.send("POST", &format!("/v1/walls/{}/reads", self.wall), None, Some(&json!({"unit": unit.to_string(), "proof": proof})))
    }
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
fn with(mut body: Value, part: &str, value: Value) -> Result<Value, Failure> {
    let Some(parts) = body.as_object_mut() else {
        return Err(Failure::missing("object", &body));
    };
    let _earlier = parts.insert(String::from(part), value);
    Ok(body)
}

fn text(value: &str) -> Value {
    json!({"type": "text", "value": value})
}

/// The facts of a read as (attribute, stance number) pairs.
fn stances(reply: &Reply) -> Result<Vec<(String, i64)>, Failure> {
    let facts = reply.body.get("facts").and_then(Value::as_array).ok_or_else(|| Failure::missing("facts", reply))?;
    facts
        .iter()
        .map(|fact| {
            let attribute = fact.get("attribute").and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing("attribute", fact))?;
            let stance = fact.get("stance").and_then(Value::as_i64).ok_or_else(|| Failure::missing("stance", fact))?;
            Ok((attribute, stance))
        })
        .collect()
}

/// A body applied, a unit started by its kind's name, a fact stated and taken back, each read back over HTTP, and an act of the old form
/// beside them.
#[test]
fn correct_the_parts_of_a_body_are_applied_over_http_and_read_back() -> Result<(), Failure> {
    let server = Server::start()?;
    let client = Client::found(&server)?;
    let note = id::issue();
    let limits = json!({"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": "any"});
    let declaring = with(body("declares a note and a measure"), "declarations", json!([{"fact": {"attribute": note.to_string(), "required": false, "limits": limits}}, {"measure": id::issue().to_string()}]))?;
    let _declared = client.act_body(&server, &declaring, &Operation::Declare)?.applied("the declarations of a body")?;
    // A start by the kind's name and version: the unit is the id the engine issued, which the reply names.
    let starting = with(body("starts an agent"), "starts", json!([{"kind": "Agent", "version": 1_i64, "facts": [{"attribute": STATE.to_string(), "value": text("active"), "stance": "assert"}]}]))?;
    let started = client.act_body(&server, &starting, &Operation::Start)?;
    let _start = started.applied("the start of a body")?;
    let unit = *started.units()?.first().ok_or_else(|| Failure::missing("unit the start names", &started))?;
    let held = stances(&client.read(&server, unit)?)?;
    let want = vec![(STATE.to_string(), 1)];
    if held != want {
        return Err(Failure::unequal("the started unit's facts, its state asserted", &want, &held));
    }
    // The declared note is the wall's now: a start of the same kind that names it is judged by its kind, which does not describe it.
    let named = with(body("starts an agent that names the note"), "starts", json!([{"kind": "Agent", "version": 1_i64, "facts": [{"attribute": note.to_string(), "value": text("a note"), "stance": "assert"}]}]))?;
    client.act_body(&server, &named, &Operation::Start)?.refused(409, "JG1205", "a fact the kind does not describe")?;
    // An act of the old form still applies on the same wall.
    let old = Command::new(client.signer()?, String::from("an act of the old form"), Vec::new())?.starting(Starting::of_version(&agent_kind(client.wall)?)?.stating(active()?));
    let bytes = Command::encode(&old)?;
    let _old_form = server.send("POST", &format!("/v1/walls/{}/acts", client.wall), None, Some(&json!({"command": contract::wire::base64(&bytes)})))?.applied("an act of the old form")?;
    Ok(())
}

#[test]
fn enforced_a_body_changed_after_signing_is_refused_jg417_over_http() -> Result<(), Failure> {
    let server = Server::start()?;
    let client = Client::found(&server)?;
    let signed = body("starts an agent").to_string();
    let changed = with(body("starts an agent"), "reason", json!("another reason"))?.to_string();
    client.act_text(&server, &signed, &changed, &Operation::Start)?.refused(403, "JG417", "a body changed after signing")
}

#[test]
fn correct_a_body_that_is_not_json_is_refused_jg1700_after_its_proof_over_http() -> Result<(), Failure> {
    let server = Server::start()?;
    let client = Client::found(&server)?;
    let garbage = "{not json";
    client.act_text(&server, garbage, garbage, &Operation::Start)?.refused(400, "JG1700", "a signed body that is not JSON")
}

/// A sample of a wire type written from its schema alone: an id for an id, one letter for a text, nothing for bytes, 0 for a whole
/// number, the nested sample for an object and no field for an optional one.
fn sample(schema: &Value) -> Result<Value, Failure> {
    let fields = schema.as_object().ok_or_else(|| Failure::missing("object of a schema", schema))?;
    let mut made = serde_json::Map::new();
    for (name, field) in fields {
        let kind = field.get("type").and_then(Value::as_str).ok_or_else(|| Failure::missing("type", field))?;
        let optional = field.get("optional").and_then(Value::as_bool) == Some(true);
        let value = match kind {
            "id" => json!(id::issue().to_string()),
            "text" => json!("x"),
            "base64" => json!(""),
            "integer" => json!(0_i64),
            "object" => sample(field.get("fields").ok_or_else(|| Failure::missing("fields", field))?)?,
            other => return Err(Failure::standing("a type of a field the contract does not name", &[other]).within(name)),
        };
        if !optional {
            let _earlier = made.insert(name.clone(), value);
        }
    }
    Ok(Value::Object(made))
}

/// Each wire type read from a sample its contract schema makes, and refused with one field more: the contract names exactly the fields
/// the type takes.
fn types_equal_contract<T: serde::de::DeserializeOwned>(schema: &Value, name: &str) -> Result<(), Failure> {
    let made = sample(schema)?;
    let _read: T = serde_json::from_value(made.clone()).map_err(|why| Failure::from(why).within("the sample its contract makes").within(name))?;
    let extra = with(made, "a_field_the_contract_does_not_name", json!(1_i64))?;
    match serde_json::from_value::<T>(extra) {
        Err(_unknown_field) => Ok(()),
        Ok(_taken) => Err(Failure::missing("refusal of a field the type's contract does not name", name)),
    }
}

#[test]
fn compatible_the_contract_read_back_equals_the_wire_types() -> Result<(), Failure> {
    let server = Server::start()?;
    let contract = server.send("GET", "/v1/contract", None, None)?;
    if contract.body.get("version").and_then(Value::as_i64) != Some(33) || contract::CONTRACT_VERSION != 33 {
        return Err(Failure::unequal("the contract's version", &33, &contract));
    }
    let routes = contract.body.get("routes").and_then(Value::as_array).ok_or_else(|| Failure::missing("routes", &contract))?;
    let body_of = |path: &str| -> Result<Value, Failure> {
        routes.iter().find(|route| route.get("path").and_then(Value::as_str) == Some(path) && route.get("body").is_some()).and_then(|route| route.get("body")).cloned().ok_or_else(|| Failure::missing("body of the route in the contract", path))
    };
    let wire = [
        ("/v1/walls", contract::wire::FoundationBody::schema()),
        ("/v1/walls/{wall}/founding", contract::wire::FoundingBody::schema()),
        ("/v1/products/{product}/walls/{wall}/acts", contract::wire::ActBody::schema()),
        ("/v1/products/{product}/walls/{wall}/reads",contract::wire::ReadBody::schema()),
        ("/v1/platform/developer", contract::wire::Start::schema()),
        ("/v1/platform/products", contract::wire::ProductBody::schema()),
        ("/v1/platform/products/{product}/members", contract::wire::MemberBody::schema()),
    ];
    for (path, declared) in &wire {
        let named = body_of(path)?;
        if named != *declared {
            return Err(Failure::unequal("the contract's body, the type's schema", declared, &named).within(path));
        }
    }
    let proof = contract::wire::ProofBody::schema();
    if contract.body.get("proof") != Some(&proof) {
        return Err(Failure::unequal("the contract's proof, the type's schema", &proof, &contract.body.get("proof")));
    }
    types_equal_contract::<contract::wire::FoundationBody>(&contract::wire::FoundationBody::schema(), "FoundationBody")?;
    types_equal_contract::<contract::wire::FoundingBody>(&contract::wire::FoundingBody::schema(), "FoundingBody")?;
    types_equal_contract::<contract::wire::CommandActBody>(&contract::wire::CommandActBody::schema(), "CommandActBody")?;
    types_equal_contract::<contract::wire::BodyActBody>(&contract::wire::BodyActBody::schema(), "BodyActBody")?;
    types_equal_contract::<contract::wire::ReadBody>(&contract::wire::ReadBody::schema(), "ReadBody")?;
    types_equal_contract::<contract::wire::Start>(&contract::wire::Start::schema(), "Start")?;
    types_equal_contract::<contract::wire::ProductBody>(&contract::wire::ProductBody::schema(), "ProductBody")?;
    types_equal_contract::<contract::wire::MemberBody>(&contract::wire::MemberBody::schema(), "MemberBody")?;
    types_equal_contract::<contract::wire::ProofBody>(&contract::wire::ProofBody::schema(), "ProofBody")
}
