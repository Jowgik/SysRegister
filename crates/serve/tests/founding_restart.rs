//! Defect 100 over real HTTP (ADR 0005 section 3, contract 13): a wall issued by `POST /v1/walls` and founded after the front that
//! issued it stopped is founded by the front started after it, in the environment the founding names, since the key service holds the
//! issue and the front's memory does not. Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.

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
use test_units::wall::{STATE, shown, widest};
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
    fn create() -> Result<Self, String> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-founding-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(shown)?;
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
    fn applied(&self, what: &str) -> Result<Uuid, String> {
        if self.status == 200 && self.body.get("outcome").and_then(Value::as_str) == Some("applied") {
            self.body.get("transaction").and_then(Value::as_str).ok_or_else(|| format!("{what}: no transaction in {self:?}")).and_then(|text| id::parse(text).map_err(shown))
        } else {
            Err(format!("{what}: want applied, got {self:?}"))
        }
    }

    /// The reply must have this status and this code.
    fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), String> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) {
            Ok(())
        } else {
            Err(format!("{what}: want {status} {code}, got {self:?}"))
        }
    }
}

/// The front's binary, built once by the workspace's own cargo in the profile this test was built in: the binary stays in the `front`
/// package, and this crate's tests speak to it over the wire.
fn front_binary() -> Result<std::path::PathBuf, String> {
    static BUILT: std::sync::OnceLock<Result<std::path::PathBuf, String>> = std::sync::OnceLock::new();
    BUILT
        .get_or_init(|| {
            let mut build = std::process::Command::new(env!("CARGO"));
            let _args = build.args(["build", "--locked", "-p", "front", "--bins"]).current_dir(env!("CARGO_MANIFEST_DIR"));
            if !cfg!(debug_assertions) {
                let _release = build.arg("--release");
            }
            let status = build.status().map_err(shown)?;
            if !status.success() {
                return Err(format!("the front's binary was not built: {status}"));
            }
            let exe = std::env::current_exe().map_err(shown)?;
            let dir = exe.parent().and_then(std::path::Path::parent).ok_or_else(|| String::from("the test binary has no target folder"))?;
            Ok(dir.join("sreg-front"))
        })
        .clone()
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
    fn start(stores: &'a Stores) -> Result<Self, String> {
        let portal_key = OriginKey::new(|_named| id::issue(), &stores.portal).map_err(shown)?.public();
        let mut child = std::process::Command::new(front_binary()?)
            .envs(stores.environment.clone())
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", stores.sandbox.url())
            .env("SREG_LIVE_URL", stores.live.url())
            .env("SREG_KEYS_URL", stores.keys.url())
            .env("SREG_PORTAL_KEY", contract::wire::base64(&portal_key.bytes()))
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(shown)?;
        let stdout = child.stdout.take().ok_or_else(|| String::from("the front has no stdout"))?;
        let mut line = String::new();
        let _read = BufReader::new(stdout).read_line(&mut line).map_err(shown)?;
        let address = line.trim().strip_prefix("listening ").ok_or_else(|| format!("the front did not listen: {line:?}"))?.to_owned();
        Ok(Self { child, address, stores })
    }

    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, `body` as JSON.
    fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, String> {
        let mut stream = TcpStream::connect(&self.address).map_err(shown)?;
        let sent = match body {
            Some(json) => json.to_string(),
            None => String::new(),
        };
        let mut request = format!("{method} {path} HTTP/1.1\r\nhost: front\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n", sent.len());
        if let Some(proof) = proof {
            request.push_str(&format!("jowgik-proof: {proof}\r\n"));
        }
        request.push_str("\r\n");
        request.push_str(&sent);
        stream.write_all(request.as_bytes()).map_err(shown)?;
        let mut reply = String::new();
        let _read = stream.read_to_string(&mut reply).map_err(shown)?;
        let (head, text) = reply.split_once("\r\n\r\n").ok_or_else(|| format!("no head in {reply:?}"))?;
        let status = head.split(' ').nth(1).ok_or_else(|| format!("no status in {head:?}"))?.parse::<u16>().map_err(shown)?;
        Ok(Reply { status, body: serde_json::from_str(text).map_err(|why| format!("{why}: {text:?}"))? })
    }

    /// The request sent on the portal's order: its proof over the request, made with the portal's secret.
    fn portal(&self, method: &str, path: &str, body: &Value) -> Result<Reply, String> {
        let portal = support::project::Portal::of(&self.send("GET", "/v1/platform", None, None)?.body, &self.stores.portal)?;
        self.send(method, path, Some(&portal.proof(method, path, Some(body))?), Some(body))
    }

    /// A wall issued in `environment`: its id.
    fn issue(&self, environment: &str) -> Result<Uuid, String> {
        let issued = self.portal("POST", "/v1/walls", &json!({"environment": environment}))?;
        id::parse(issued.body.get("wall").and_then(Value::as_str).ok_or_else(|| format!("no wall in {issued:?}"))?).map_err(shown)
    }

    /// The founding of `wall` sent with `body`.
    fn found(&self, wall: Uuid, body: &Value) -> Result<Reply, String> {
        self.portal("POST", &format!("/v1/walls/{wall}/founding"), body)
    }
}

/// The founding body of `wall`, its act signed by a first key made here, naming `environment` when one is given (contract 13) and none
/// when not (contract 12).
fn founding_body(wall: Uuid, environment: Option<&str>) -> Result<Value, String> {
    let (origin, key, action, secret) = (id::issue(), id::issue(), id::issue(), secret());
    let first = Starting::of_version(&agent_kind(wall)?).map_err(shown)?;
    let agent = first.unit();
    let origin_key = OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => key, KeyNamed::Agent => agent }, &secret).map_err(shown)?;
    let public = origin_key.public();
    let named = |name: Named| match name {
        Named::Wall => wall,
        Named::Id => id::issue(),
        Named::Agent => agent,
        Named::Action => action,
    };
    let signer = trigger::claim::Signer::new(origin_key, named, Custom::Absent).map_err(shown)?;
    let state = FactDeclaration::parse(&STATE.to_string(), &widest(FactType::Text)).map_err(shown)?;
    let carried = Carried::declared(wall, &agent_kind(wall)?, [&state]).map_err(shown)?;
    let mut founding = Founding::new(signer, String::from("founds the wall"), first, &carried).map_err(shown)?.declaring(state);
    for operation in engine::grant::operations() {
        founding = founding.granting(operation);
    }
    let command = Command::try_from(founding).map_err(shown)?;
    let mut body = json!({
        "command": contract::wire::base64(&Command::encode(&command).map_err(shown)?),
        "key": {"origin": origin.to_string(), "id": key.to_string(), "agent": agent.to_string(), "public": contract::wire::base64(&public.bytes())},
    });
    if let (Some(named), Value::Object(fields)) = (environment, &mut body) {
        let _none = fields.insert(String::from("environment"), Value::String(String::from(named)));
    }
    Ok(body)
}

/// The Agent kind a wall founded as its own project declares: its state and no other fact.
fn agent_kind(project: Uuid) -> Result<Version<unit::agent::Agent>, String> {
    let body = unit::agent::Agent::new(STATE, "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?;
    Ok(unit::shelf::Shelf::<unit::agent::Agent>::of(project).declared("Agent", body).map_err(shown)?.1)
}

fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// The key name a founding answered starts with `prefix`, its environment's.
fn named_in(reply: &Reply, prefix: &str, what: &str) -> Result<(), String> {
    match reply.body.get("key").and_then(Value::as_str) {
        Some(name) if name.starts_with(prefix) => Ok(()),
        _other => Err(format!("{what}: want a key named {prefix}..., got {reply:?}")),
    }
}

#[test]
fn connected_a_wall_issued_before_a_restart_is_founded_after_it_in_the_environment_named() -> Result<(), String> {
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
fn enforced_a_founding_naming_another_environment_than_its_issue_is_refused() -> Result<(), String> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let wall = server.issue("sandbox")?;
    server.found(wall, &founding_body(wall, Some("live"))?)?.refused(409, "JG1517", "a sandbox wall founded as live")?;
    server.found(wall, &founding_body(wall, Some("staging"))?)?.refused(400, "JG1509", "a founding naming no environment the engine knows")?;
    let _transaction = server.found(wall, &founding_body(wall, Some("sandbox"))?)?.applied("the founding in its own environment")?;
    Ok(())
}

#[test]
fn compatible_a_contract_12_founding_by_the_front_that_issued_it_is_applied() -> Result<(), String> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let wall = server.issue("sandbox")?;
    let founded = server.found(wall, &founding_body(wall, None)?)?;
    let _transaction = founded.applied("a founding with no environment")?;
    named_in(&founded, "sreg_key_test_", "a founding with no environment")
}
