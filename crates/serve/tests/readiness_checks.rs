//! `POST /v1/walls/{wall}/readiness-runs` over real HTTP (ADR 0005 section 7; design.md section 11: "callers retry by key"): check 4
//! sends the wall's latest origin-signed act to its writer twice and passes only when both answers are that act's recorded outcome and
//! the wall still holds one act for it; the run adds no act to the wall's record, run once or twice. Tests use no assert macro
//! (clippy.toml): each returns `Result<(), String>`.

use base::fact::FactType;
use base::id::{self, Uuid};
use contract::wire::Asked;
use engine::command::{Command, Founding, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Child, Stdio};
use support::database::Database;
use test_units::wall::{STATE, shown, widest};
use trigger::claim::{Claim, Custom, Named};
use trigger::key::{KeyNamed, OriginKey};
use unit::shelf::Version;

/// The front's binary, started on fresh databases with a product folder of its own; it is killed, then its databases dropped and its
/// folder and sealer key removed, when the test ends.
struct Server {
    child: Child,
    address: String,
    sealer_key: PathBuf,
    product_dir: PathBuf,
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
        let _folder = std::fs::remove_dir_all(&self.product_dir);
    }
}

/// One HTTP reply: its status and its JSON.
#[derive(Debug)]
struct Reply {
    status: u16,
    body: Value,
}

/// The front's binary, built once by the workspace's own cargo in the profile this test was built in.
fn front_binary() -> Result<PathBuf, String> {
    static BUILT: std::sync::OnceLock<Result<PathBuf, String>> = std::sync::OnceLock::new();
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
        let made = id::issue();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-readiness-{made}.key"));
        let product_dir = std::env::temp_dir().join(format!("jowgik-front-readiness-{made}"));
        std::fs::create_dir_all(&product_dir).map_err(shown)?;
        let mut child = std::process::Command::new(front_binary()?)
            .envs(support::head_store(&sealer_key)?)
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", sandbox.url())
            .env("SREG_LIVE_URL", live.url())
            .env("SREG_KEYS_URL", keys.url())
            .env("SREG_PORTAL_KEY", contract::wire::base64(&portal_key.bytes()))
            .env("SREG_PRODUCT_DIR", &product_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(shown)?;
        let stdout = child.stdout.take().ok_or_else(|| String::from("the front has no stdout"))?;
        let mut line = String::new();
        let _read = BufReader::new(stdout).read_line(&mut line).map_err(shown)?;
        let address = line.trim().strip_prefix("listening ").ok_or_else(|| format!("the front did not listen: {line:?}"))?.to_owned();
        Ok(Self { child, address, sealer_key, product_dir, portal, _sandbox: sandbox, _live: live, _keys: keys })
    }

    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, `sent` as the body's exact text.
    fn send(&self, method: &str, path: &str, proof: Option<&Value>, sent: &str) -> Result<Reply, String> {
        let mut stream = TcpStream::connect(&self.address).map_err(shown)?;
        let mut request = format!("{method} {path} HTTP/1.1\r\nhost: front\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n", sent.len());
        if let Some(proof) = proof {
            request.push_str(&format!("jowgik-proof: {proof}\r\n"));
        }
        request.push_str("\r\n");
        request.push_str(sent);
        stream.write_all(request.as_bytes()).map_err(shown)?;
        let mut reply = String::new();
        let _read = stream.read_to_string(&mut reply).map_err(shown)?;
        let (head, text) = reply.split_once("\r\n\r\n").ok_or_else(|| format!("no head in {reply:?}"))?;
        let status = head.split(' ').nth(1).ok_or_else(|| format!("no status in {head:?}"))?.parse::<u16>().map_err(shown)?;
        Ok(Reply { status, body: serde_json::from_str(text).map_err(|why| format!("{why}: {text:?}"))? })
    }

    /// A JSON request: the body's text is the JSON's own.
    fn send_json(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, String> {
        let sent = match body {
            Some(json) => json.to_string(),
            None => String::new(),
        };
        self.send(method, path, proof, &sent)
    }
}

/// A developer's side of a sandbox wall: its id, the origin and agent its keys belong to, the key it signs with and the transaction
/// of its founding act.
struct Client {
    wall: Uuid,
    origin: Uuid,
    agent: Uuid,
    action: Uuid,
    key: Uuid,
    secret: Vec<u8>,
    founding: Uuid,
}

impl Client {
    fn origin_key(&self) -> Result<OriginKey, String> {
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, &self.secret).map_err(shown)
    }

    fn signer(&self) -> Result<trigger::claim::Signer, String> {
        let custom = format!("key-{}", id::issue());
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => id::issue(),
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        trigger::claim::Signer::new(self.origin_key()?, named, Custom::Key(custom)).map_err(shown)
    }

    /// A wall issued by the front in the sandbox and founded by this client's first key through the old form, as its own project.
    fn found(server: &Server) -> Result<Self, String> {
        let portal = support::project::Portal::of(&server.send_json("GET", "/v1/platform", None, None)?.body, &server.portal)?;
        let asked = json!({"environment": "sandbox"});
        let issued = server.send_json("POST", "/v1/walls", Some(&portal.proof("POST", "/v1/walls", Some(&asked))?), Some(&asked))?;
        let wall = id::parse(issued.body.get("wall").and_then(Value::as_str).ok_or_else(|| format!("no wall in {issued:?}"))?).map_err(shown)?;
        let first = Starting::of_version(&agent_kind(wall)?).map_err(shown)?;
        let mut client = Self { wall, origin: id::issue(), agent: first.unit(), action: id::issue(), key: id::issue(), secret: secret(), founding: id::issue() };
        let public = client.origin_key()?.public();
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
        let founded = server.send_json("POST", &target, Some(&portal.proof("POST", &target, Some(&body))?), Some(&body))?;
        if founded.status != 200 || founded.body.get("outcome").and_then(Value::as_str) != Some("applied") {
            return Err(format!("the founding act: want applied, got {founded:?}"));
        }
        client.founding = id::parse(held_text(&founded.body, "transaction")?).map_err(shown)?;
        Ok(client)
    }

    /// The proof of a wall operation: a claim over `Asked::request`'s hash of the method, the target and the body's exact text,
    /// signed by this client's key now.
    fn proof(&self, asked: Asked, method: &str, target: &str, body: &str) -> Result<Value, String> {
        let key = self.origin_key()?;
        let hash = asked.request(self.wall, method, target, body.as_bytes()).map_err(shown)?;
        let made = id::issue();
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => made,
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        let received = Claim::new(&key, named, hash, Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)?;
        Ok(contract::wire::ProofBody::shown(&received))
    }

    /// The ids of the wall's acts, in sealed order, from `GET /v1/walls/{wall}/acts`.
    fn acts(&self, server: &Server) -> Result<Vec<String>, String> {
        let target = format!("/v1/walls/{}/acts", self.wall);
        let listed = server.send("GET", &target, Some(&self.proof(Asked::Acts, "GET", &target, "")?), "")?;
        if listed.status != 200 {
            return Err(format!("the acts list: want 200, got {listed:?}"));
        }
        let acts = field(&listed.body, "acts")?.as_array().ok_or_else(|| format!("acts is no list in {listed:?}"))?;
        acts.iter().map(|act| held_text(act, "id").map(String::from)).collect()
    }

    /// One readiness run of kind version 1: its six checks, in order.
    fn readiness(&self, server: &Server) -> Result<Vec<Value>, String> {
        let target = format!("/v1/walls/{}/readiness-runs", self.wall);
        let body = json!({"version": 1}).to_string();
        let run = server.send("POST", &target, Some(&self.proof(Asked::ReadinessRuns, "POST", &target, &body)?), &body)?;
        if run.status != 200 {
            return Err(format!("the readiness run: want 200, got {run:?}"));
        }
        let checks = field(&run.body, "checks")?.as_array().ok_or_else(|| format!("checks is no list in {run:?}"))?;
        let numbers: Vec<Option<i64>> = checks.iter().map(|check| check.get("number").and_then(Value::as_i64)).collect();
        if numbers != [Some(1), Some(2), Some(3), Some(4), Some(5), Some(6)] {
            return Err(format!("the readiness run: want checks 1 to 6 in order, got {run:?}"));
        }
        Ok(checks.clone())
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

/// Check 4 of `checks` passed, naming the founding act as the one sent twice.
fn sent_twice_passed(checks: &[Value], founding: Uuid, run: &str) -> Result<(), String> {
    let check = checks.get(3).ok_or_else(|| format!("{run}: no check 4"))?;
    let words = held_text(check, "words")?;
    let named = format!("The act {founding} was sent twice by its trigger ");
    if held_text(check, "outcome")? != "passed" || !words.starts_with(&named) || !words.ends_with("both answers are its recorded outcome, and the wall holds one act for it.") {
        return Err(format!("{run}: want check 4 passed on the founding act {founding}, got {check:?}"));
    }
    Ok(())
}

#[test]
fn correct_a_command_sent_twice_is_answered_once_and_the_wall_holds_one_act() -> Result<(), String> {
    let server = Server::start()?;
    let client = Client::found(&server)?;
    let before = client.acts(&server)?;
    if before != [client.founding.to_string()] {
        return Err(format!("the wall before the run: want the founding act {} alone, got {before:?}", client.founding));
    }
    let checks = client.readiness(&server)?;
    sent_twice_passed(&checks, client.founding, "the first run")?;
    let after = client.acts(&server)?;
    if after != before {
        return Err(format!("the first run added to the wall's acts: before {before:?}, after {after:?}"));
    }
    let again = client.readiness(&server)?;
    sent_twice_passed(&again, client.founding, "the second run")?;
    let last = client.acts(&server)?;
    if last != before {
        return Err(format!("the second run added to the wall's acts: before {before:?}, after {last:?}"));
    }
    Ok(())
}
