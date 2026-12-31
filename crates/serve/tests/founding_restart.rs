//! Defect 100 over real HTTP (ADR 0005 section 3, contract 13): a wall issued by `POST /v1/walls` and founded after the front that
//! issued it stopped is founded by the front started after it, in the environment the founding names, since the key service holds the
//! issue and the front's memory does not. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use base::fact::FactType;
use base::id::{self, Uuid};
use engine::command::{Command, Founding, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use support::database::Database;
use support::failure::Failure;
use test_units::wall::{STATE, widest};
use trigger::claim::{Custom, Named};
use trigger::key::{KeyNamed, OriginKey};
use unit::shelf::Version;

/// The databases, the head store's settings and the portal's secret a front runs on, all of which outlive each front that runs on them.
struct Stores {
    sandbox: Database,
    live: Database,
    keys: Database,
    sealer_key: std::path::PathBuf,
    environment: [(&'static str, std::ffi::OsString); 3],
    portal: Vec<u8>,
}

impl Drop for Stores {
    fn drop(&mut self) {
        let _removed = std::fs::remove_file(&self.sealer_key);
    }
}

impl Stores {
    fn create() -> Result<Self, Failure> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-founding-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(|why| Failure::file(&sealer_key, why))?;
        Ok(Self { sandbox, live, keys, sealer_key, environment, portal: secret() })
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

/// The front's binary on `Stores`, killed when dropped: what it held in memory goes with it.
struct Server<'a> {
    child: Child,
    address: String,
    stores: &'a Stores,
}

impl Drop for Server<'_> {
    fn drop(&mut self) {
        let _killed = self.child.kill();
        let _waited = self.child.wait();
    }
}

impl<'a> Server<'a> {
    fn start(stores: &'a Stores) -> Result<Self, Failure> {
        let portal_key = OriginKey::new(|_named| id::issue(), &stores.portal)?.public();
        let mut child = std::process::Command::new(front_binary()?)
            .envs(stores.environment.clone())
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", stores.sandbox.url())
            .env("SREG_LIVE_URL", stores.live.url())
            .env("SREG_KEYS_URL", stores.keys.url())
            .env("SREG_PORTAL_KEY", contract::wire::base64(&portal_key.bytes()))
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let stdout = child.stdout.take().ok_or_else(|| Failure::missing("stdout", &child))?;
        let mut line = String::new();
        let _read = BufReader::new(stdout).read_line(&mut line)?;
        let address = line.trim().strip_prefix("listening ").ok_or_else(|| Failure::missing("address the front listens on", &line))?.to_owned();
        Ok(Self { child, address, stores })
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

    /// The request sent on the portal's order: its proof over the request, made with the portal's secret.
    fn portal(&self, method: &str, path: &str, body: &Value) -> Result<Reply, Failure> {
        let portal = support::project::Portal::of(&self.send("GET", "/v1/platform", None, None)?.body, &self.stores.portal)?;
        self.send(method, path, Some(&portal.proof(method, path, Some(body))?), Some(body))
    }

    /// A wall issued in `environment`: its id.
    fn issue(&self, environment: &str) -> Result<Uuid, Failure> {
        let issued = self.portal("POST", "/v1/walls", &json!({"environment": environment}))?;
        Ok(id::parse(issued.body.get("wall").and_then(Value::as_str).ok_or_else(|| Failure::missing("wall", &issued))?)?)
    }

    /// The founding of `wall` sent with `body`.
    fn found(&self, wall: Uuid, body: &Value) -> Result<Reply, Failure> {
        self.portal("POST", &format!("/v1/walls/{wall}/founding"), body)
    }
}

/// The founding body of `wall`, its act signed by a first key made here, naming `environment` when one is given (contract 13) and none
/// when not (contract 12).
fn founding_body(wall: Uuid, environment: Option<&str>) -> Result<Value, Failure> {
    let (origin, key, action, secret) = (id::issue(), id::issue(), id::issue(), secret());
    let first = Starting::of_version(&agent_kind(wall)?)?;
    let agent = first.unit();
    let origin_key = OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => key, KeyNamed::Agent => agent }, &secret)?;
    let public = origin_key.public();
    let named = |name: Named| match name {
        Named::Wall => wall,
        Named::Id => id::issue(),
        Named::Agent => agent,
        Named::Action => action,
    };
    let signer = trigger::claim::Signer::new(origin_key, named, Custom::Absent)?;
    let state = FactDeclaration::parse(&STATE.to_string(), &widest(&FactType::Text))?;
    let carried = Carried::declared(wall, &agent_kind(wall)?, [&state])?;
    let mut founding = Founding::new(signer, String::from("founds the wall"), first, &carried)?.declaring(state);
    for operation in engine::grant::operations() {
        founding = founding.granting(operation);
    }
    let command = Command::try_from(founding)?;
    let mut body = json!({
        "command": contract::wire::base64(&Command::encode(&command)?),
        "key": {"origin": origin.to_string(), "id": key.to_string(), "agent": agent.to_string(), "public": contract::wire::base64(&public.bytes())},
    });
    if let (Some(named), Value::Object(fields)) = (environment, &mut body) {
        let _none = fields.insert(String::from("environment"), Value::String(String::from(named)));
    }
    Ok(body)
}

/// The Agent kind a wall founded as its own project declares: its state and no other fact.
fn agent_kind(project: Uuid) -> Result<Version<unit::agent::Agent>, Failure> {
    let body = unit::agent::Agent::new(STATE, "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open)?;
    Ok(unit::shelf::Shelf::<unit::agent::Agent>::of(project).declared("Agent", body)?.1)
}

fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// The key name a founding answered starts with `prefix`, its environment's.
fn named_in(reply: &Reply, prefix: &str, what: &str) -> Result<(), Failure> {
    match reply.body.get("key").and_then(Value::as_str) {
        Some(name) if name.starts_with(prefix) => Ok(()),
        Some(_) | None => Err(Failure::unequal("the start of the key's name", prefix, reply).within(what)),
    }
}

#[test]
fn connected_a_wall_issued_before_a_restart_is_founded_after_it_in_the_environment_named() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let (sandbox, live) = {
        let first = Server::start(&stores)?;
        (first.issue("sandbox")?, first.issue("live")?)
    };
    let second = Server::start(&stores)?;
    let founded = second.found(sandbox, &founding_body(sandbox, Some("sandbox"))?)?;
    let _transaction = founded.applied("the sandbox wall's founding after the restart")?;
    named_in(&founded, "sreg_key_test_", "the sandbox wall's founding after the restart")?;
    let founded = second.found(live, &founding_body(live, Some("live"))?)?;
    let _transaction = founded.applied("the live wall's founding after the restart")?;
    named_in(&founded, "sreg_key_prod_", "the live wall's founding after the restart")?;
    second.found(sandbox, &founding_body(sandbox, Some("sandbox"))?)?.refused(404, "JG1505", "a second founding of the sandbox wall")
}

#[test]
fn enforced_a_founding_naming_another_environment_than_its_issue_is_refused() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let wall = server.issue("sandbox")?;
    server.found(wall, &founding_body(wall, Some("live"))?)?.refused(409, "JG1517", "a sandbox wall founded as live")?;
    server.found(wall, &founding_body(wall, Some("staging"))?)?.refused(400, "JG1509", "a founding naming no environment the engine knows")?;
    let _transaction = server.found(wall, &founding_body(wall, Some("sandbox"))?)?.applied("the founding in its own environment")?;
    Ok(())
}

#[test]
fn compatible_a_contract_12_founding_by_the_front_that_issued_it_is_applied() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let wall = server.issue("sandbox")?;
    let founded = server.found(wall, &founding_body(wall, None)?)?;
    let _transaction = founded.applied("a founding with no environment")?;
    named_in(&founded, "sreg_key_test_", "a founding with no environment")
}
