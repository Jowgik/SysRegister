//! `GET /v1/walls/{wall}/usage` over real HTTP (ADR 0008): the contract reports version 18 and lists the route with its answer schema;
//! a signed wall read answers the current UTC calendar month, the database size measured and every other meter unknown, and an
//! unsigned or forged proof is refused as every read is. Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.

use base::fact::FactType;
use base::id::{self, Uuid};
use contract::wire::Asked;
use engine::command::{Command, Founding, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use support::database::Database;
use test_units::wall::{STATE, shown, widest};
use trigger::claim::{Claim, Custom, Named};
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

impl Server {
    fn start() -> Result<Self, String> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal).map_err(shown)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-usage-{}.key", id::issue()));
        let mut child = std::process::Command::new(front_binary()?)
            .envs(support::head_store(&sealer_key)?)
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", sandbox.url())
            .env("SREG_LIVE_URL", live.url())
            .env("SREG_KEYS_URL", keys.url())
            .env("SREG_PORTAL_KEY", contract::wire::base64(&portal_key.bytes()))
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(shown)?;
        let stdout = child.stdout.take().ok_or_else(|| String::from("the front has no stdout"))?;
        let mut line = String::new();
        let _read = BufReader::new(stdout).read_line(&mut line).map_err(shown)?;
        let address = line.trim().strip_prefix("listening ").ok_or_else(|| format!("the front did not listen: {line:?}"))?.to_owned();
        Ok(Self { child, address, sealer_key, portal, _sandbox: sandbox, _live: live, _keys: keys })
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
    fn origin_key(&self, secret: &[u8]) -> Result<OriginKey, String> {
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, secret).map_err(shown)
    }

    fn signer(&self) -> Result<trigger::claim::Signer, String> {
        let custom = format!("key-{}", id::issue());
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => id::issue(),
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        trigger::claim::Signer::new(self.origin_key(&self.secret)?, named, Custom::Key(custom)).map_err(shown)
    }

    /// A wall issued by the front in the sandbox and founded by this client's first key through the old form, as its own project.
    fn found(server: &Server) -> Result<Self, String> {
        let portal = support::project::Portal::of(&server.send("GET", "/v1/platform", None, None)?.body, &server.portal)?;
        let asked = json!({"environment": "sandbox"});
        let issued = server.send("POST", "/v1/walls", Some(&portal.proof("POST", "/v1/walls", Some(&asked))?), Some(&asked))?;
        let wall = id::parse(issued.body.get("wall").and_then(Value::as_str).ok_or_else(|| format!("no wall in {issued:?}"))?).map_err(shown)?;
        let first = Starting::of_version(&agent_kind(wall)?).map_err(shown)?;
        let client = Self { wall, origin: id::issue(), agent: first.unit(), action: id::issue(), key: id::issue(), secret: secret() };
        let public = client.origin_key(&client.secret)?.public();
        let state = FactDeclaration::parse(&STATE.to_string(), &widest(FactType::Text)).map_err(shown)?;
        let carried = Carried::declared(wall, &agent_kind(wall)?, [&state]).map_err(shown)?;
        let mut founding = Founding::new(client.signer()?, String::from("founds the wall"), first, &carried).map_err(shown)?.declaring(state);
        for operation in engine::grant::operations() {
            founding = founding.granting(operation);
        }
        let command = Command::try_from(founding).map_err(shown)?;
        let body = json!({
            "command": contract::wire::base64(&Command::encode(&command).map_err(shown)?),
            "key": {"origin": client.origin.to_string(), "id": client.key.to_string(), "agent": client.agent.to_string(), "public": contract::wire::base64(&public.bytes())},
        });
        let target = format!("/v1/walls/{wall}/founding");
        let founded = server.send("POST", &target, Some(&portal.proof("POST", &target, Some(&body))?), Some(&body))?;
        let _transaction = founded.applied("the founding act")?;
        Ok(client)
    }

    /// The proof of a claim over `hash` naming the action of `operation`, signed by the key under `secret` now.
    fn proof_of(&self, secret: &[u8], hash: [u8; 32], action: Uuid) -> Result<Value, String> {
        let key = self.origin_key(secret)?;
        let made = id::issue();
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => made,
            Named::Agent => self.agent,
            Named::Action => action,
        };
        let received = Claim::new(&key, named, hash, Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)?;
        Ok(contract::wire::ProofBody::shown(&received))
    }
}

/// The Agent kind a wall founded as its own project declares: its state and no other fact.
fn agent_kind(project: Uuid) -> Result<Version<unit::agent::Agent>, String> {
    let body = unit::agent::Agent::new(STATE, "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?;
    Ok(unit::shelf::Shelf::<unit::agent::Agent>::of(project).declared("Agent", body).map_err(shown)?.1)
}

fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, String> {
    value.get(name).ok_or_else(|| format!("no {name} in {value:?}"))
}

fn held_text<'a>(value: &'a Value, name: &str) -> Result<&'a str, String> {
    field(value, name)?.as_str().ok_or_else(|| format!("{name} is no text in {value:?}"))
}

/// Whether `text` is an ISO 8601 UTC time of the form `YYYY-MM-DDTHH:MM:SSZ`.
fn is_iso(text: &str) -> bool {
    text.len() == 20
        && text.ends_with('Z')
        && text.bytes().enumerate().all(|(at, byte)| {
            if at == 4 || at == 7 {
                byte == b'-'
            } else if at == 10 {
                byte == b'T'
            } else if at == 13 || at == 16 {
                byte == b':'
            } else if at == 19 {
                byte == b'Z'
            } else {
                byte.is_ascii_digit()
            }
        })
}

/// The meter `name` of the answer is unknown with a null value, `unit`, `source`, and `measuredAt` `measured_at`.
fn unknown_meter(body: &Value, name: &str, unit: &str, source: &str, measured_at: &str) -> Result<(), String> {
    let meter = field(body, name)?;
    if field(meter, "value")? != &Value::Null
        || held_text(meter, "unit")? != unit
        || held_text(meter, "status")? != "unknown"
        || held_text(meter, "source")? != source
        || held_text(meter, "measuredAt")? != measured_at
    {
        return Err(format!("{name}: want unknown null in {unit} from {source} at {measured_at}, got {meter:?}"));
    }
    Ok(())
}

#[test]
fn compatible_the_contract_reports_version_23_and_lists_the_usage_route() -> Result<(), String> {
    let server = Server::start()?;
    let contract = server.send("GET", "/v1/contract", None, None)?;
    if contract.status != 200 || contract.body.get("version").and_then(Value::as_i64) != Some(23) || contract::CONTRACT_VERSION != 23 {
        return Err(format!("the contract: want version 23, got {contract:?}"));
    }
    let routes = contract.body.get("routes").and_then(Value::as_array).ok_or_else(|| String::from("no routes"))?;
    let named: Vec<&Value> = routes.iter().filter(|route| route.get("path").and_then(Value::as_str) == Some("/v1/walls/{wall}/usage")).collect();
    match named.as_slice() {
        [shown] if shown.get("method").and_then(Value::as_str) == Some("GET") && shown.get("header").is_some() && shown.get("answer") == Some(&contract::answer::UsageAnswer::schema()) => Ok(()),
        other => Err(format!("the usage route in the contract: want one GET with a proof header and the answer's schema, got {other:?}")),
    }
}

#[test]
fn correct_a_signed_usage_read_answers_the_period_the_measured_database_and_unknown_meters() -> Result<(), String> {
    let server = Server::start()?;
    let client = Client::found(&server)?;
    let path = format!("/v1/walls/{}/usage", client.wall);
    let hash = Asked::Usage.hash(client.wall).map_err(shown)?;
    let proof = client.proof_of(&client.secret, hash, client.action)?;
    let reply = server.send("GET", &path, Some(&proof), None)?;
    if reply.status != 200 {
        return Err(format!("the usage read: want 200, got {reply:?}"));
    }
    let body = &reply.body;
    let period = field(body, "period")?;
    let start = held_text(period, "start")?;
    let end = held_text(period, "end")?;
    if !is_iso(start) || !start.ends_with("-01T00:00:00Z") || !is_iso(end) || start > end {
        return Err(format!("the period: want a month's first UTC midnight up to now, got {period:?}"));
    }
    let database = field(body, "databaseBytes")?;
    if !field(database, "value")?.is_number()
        || held_text(database, "unit")? != "bytes"
        || held_text(database, "status")? != "measured"
        || held_text(database, "source")? != "postgres:pg_database_size"
        || held_text(database, "measuredAt")? != end
    {
        return Err(format!("databaseBytes: want a measured number in bytes from postgres:pg_database_size at {end}, got {database:?}"));
    }
    let unknown = [
        ("awakeSeconds", "seconds", "host:awake-ledger"),
        ("pausedSeconds", "seconds", "host:awake-ledger"),
        ("lastWakeAt", "time", "host:awake-ledger"),
        ("lastPauseAt", "time", "host:awake-ledger"),
        ("cpuSeconds", "seconds", "host:cgroup-cpu"),
        ("egressBytes", "bytes", "host:net-egress"),
        ("reads", "count", "front:request-ledger"),
        ("acts", "count", "front:request-ledger"),
        ("writes", "count", "engine:transaction-ledger"),
        ("monthlyActiveUsers", "count", "engine:signed-acts"),
    ];
    for (name, unit, source) in unknown {
        unknown_meter(body, name, unit, source, end)?;
    }
    Ok(())
}

#[test]
fn enforced_the_usage_read_needs_a_valid_wall_proof() -> Result<(), String> {
    let server = Server::start()?;
    let client = Client::found(&server)?;
    let path = format!("/v1/walls/{}/usage", client.wall);
    server.send("GET", &path, None, None)?.refused(400, "JG1513", "the usage read with no proof")?;
    let hash = Asked::Usage.hash(client.wall).map_err(shown)?;
    let forged = client.proof_of(&secret(), hash, client.action)?;
    server.send("GET", &path, Some(&forged), None)?.refused(403, "JG411", "the usage read with a forged proof")
}
