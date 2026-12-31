//! `POST /v1/walls/{wall}/readiness-runs` over real HTTP (ADR 0005 section 7; design.md section 11: "callers retry by key"): check 4
//! sends the wall's latest origin-signed act to its writer twice and passes only when both answers are that act's recorded outcome and
//! the wall still holds one act for it; the run adds no act to the wall's record, run once or twice. Tests use no assert macro
//! (clippy.toml): each returns `Result<(), Failure>`.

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
use support::failure::Failure;
use test_units::wall::{STATE, widest};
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
fn front_binary() -> Result<PathBuf, Failure> {
    static BUILT: std::sync::OnceLock<Result<PathBuf, Failure>> = std::sync::OnceLock::new();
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
        let made = id::issue();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-readiness-{made}.key"));
        let product_dir = std::env::temp_dir().join(format!("jowgik-front-readiness-{made}"));
        std::fs::create_dir_all(&product_dir).map_err(|why| Failure::file(&product_dir, why))?;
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
            .spawn()?;
        let stdout = child.stdout.take().ok_or_else(|| Failure::missing("stdout", &child))?;
        let mut printed = String::new();
        let _read = BufReader::new(stdout).read_line(&mut printed)?;
        let address = printed.trim().strip_prefix("listening ").ok_or_else(|| Failure::missing("address the front listens on", &printed))?.to_owned();
        Ok(Self { child, address, sealer_key, product_dir, portal, _sandbox: sandbox, _live: live, _keys: keys })
    }

    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, `sent` as the body's exact text.
    fn send(&self, method: &str, path: &str, proof: Option<&Value>, sent: &str) -> Result<Reply, Failure> {
        let mut stream = TcpStream::connect(&self.address)?;
        let mut request = format!("{method} {path} HTTP/1.1\r\nhost: front\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n", sent.len());
        if let Some(proof) = proof {
            let header = format!("jowgik-proof: {proof}\r\n");
            request.push_str(&header);
        }
        request.push_str("\r\n");
        request.push_str(sent);
        stream.write_all(request.as_bytes())?;
        let mut reply = String::new();
        let _read = stream.read_to_string(&mut reply)?;
        let (head, text) = reply.split_once("\r\n\r\n").ok_or_else(|| Failure::missing("head", &reply))?;
        let status = head.split(' ').nth(1).ok_or_else(|| Failure::missing("status", head))?.parse::<u16>()?;
        Ok(Reply { status, body: serde_json::from_str(text).map_err(|why| Failure::from(why).within(text))? })
    }

    /// A JSON request: the body's text is the JSON's own.
    fn send_json(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, Failure> {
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
    fn origin_key(&self) -> Result<OriginKey, Failure> {
        Ok(OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, &self.secret)?)
    }

    fn signer(&self) -> Result<trigger::claim::Signer, Failure> {
        let custom = format!("key-{}", id::issue());
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => id::issue(),
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        Ok(trigger::claim::Signer::new(self.origin_key()?, named, Custom::Key(custom))?)
    }

    /// A wall issued by the front in the sandbox and founded by this client's first key through the old form, as its own project.
    fn found(server: &Server) -> Result<Self, Failure> {
        let portal = support::project::Portal::of(&server.send_json("GET", "/v1/platform", None, None)?.body, &server.portal)?;
        let asked = json!({"environment": "sandbox"});
        let issued = server.send_json("POST", "/v1/walls", Some(&portal.proof("POST", "/v1/walls", Some(&asked))?), Some(&asked))?;
        let wall = id::parse(issued.body.get("wall").and_then(Value::as_str).ok_or_else(|| Failure::missing("wall", &issued))?)?;
        let first = Starting::of_version(&agent_kind(wall)?)?;
        let mut client = Self { wall, origin: id::issue(), agent: first.unit(), action: id::issue(), key: id::issue(), secret: secret(), founding: id::issue() };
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
        let founded = server.send_json("POST", &target, Some(&portal.proof("POST", &target, Some(&body))?), Some(&body))?;
        if founded.status != 200 || founded.body.get("outcome").and_then(Value::as_str) != Some("applied") {
            return Err(Failure::unequal("the outcome of the founding act", "applied", &founded));
        }
        client.founding = id::parse(held_text(&founded.body, "transaction")?)?;
        Ok(client)
    }

    /// The proof of a wall operation: a claim over `Asked::request`'s hash of the method, the target and the body's exact text,
    /// signed by this client's key now.
    fn proof(&self, asked: Asked, method: &str, target: &str, body: &str) -> Result<Value, Failure> {
        let key = self.origin_key()?;
        let hash = asked.request(self.wall, method, target, body.as_bytes())?;
        let made = id::issue();
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => made,
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        let received = Claim::new(&key, named, hash, Custom::Absent)?.sign(&key)?;
        Ok(contract::wire::ProofBody::shown(&received))
    }

    /// The ids of the wall's acts, in sealed order, from `GET /v1/walls/{wall}/acts`.
    fn acts(&self, server: &Server) -> Result<Vec<String>, Failure> {
        let target = format!("/v1/walls/{}/acts", self.wall);
        let listed = server.send("GET", &target, Some(&self.proof(Asked::Acts, "GET", &target, "")?), "")?;
        if listed.status != 200 {
            return Err(Failure::unequal("the status of the acts list", &200, &listed));
        }
        let acts = field(&listed.body, "acts")?.as_array().ok_or_else(|| Failure::missing("list of acts", &listed))?;
        acts.iter().map(|act| held_text(act, "id").map(String::from)).collect()
    }

    /// One readiness run of kind version 1: its six checks, in order.
    fn readiness(&self, server: &Server) -> Result<Vec<Value>, Failure> {
        let target = format!("/v1/walls/{}/readiness-runs", self.wall);
        let body = json!({"version": 1_i64}).to_string();
        let run = server.send("POST", &target, Some(&self.proof(Asked::ReadinessRuns, "POST", &target, &body)?), &body)?;
        if run.status != 200 {
            return Err(Failure::unequal("the status of the readiness run", &200, &run));
        }
        let checks = field(&run.body, "checks")?.as_array().ok_or_else(|| Failure::missing("list of checks", &run))?;
        let numbers: Vec<Option<i64>> = checks.iter().map(|check| check.get("number").and_then(Value::as_i64)).collect();
        let want = [Some(1), Some(2), Some(3), Some(4), Some(5), Some(6)];
        if numbers != want {
            return Err(Failure::unequal("the numbers of the readiness run's checks, in order", &want, &numbers).within(&run));
        }
        Ok(checks.clone())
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

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, Failure> {
    value.get(name).ok_or_else(|| Failure::missing("field", value).within(name))
}

fn held_text<'a>(value: &'a Value, name: &str) -> Result<&'a str, Failure> {
    field(value, name)?.as_str().ok_or_else(|| Failure::missing("text in the field", value).within(name))
}

/// Check 4 of `checks` passed, naming the founding act as the one sent twice.
fn sent_twice_passed(checks: &[Value], founding: Uuid, run: &str) -> Result<(), Failure> {
    let check = checks.get(3).ok_or_else(|| Failure::missing("check 4", checks).within(run))?;
    let words = held_text(check, "words")?;
    let named = format!("The act {founding} was sent twice by its trigger ");
    if held_text(check, "outcome")? != "passed" || !words.starts_with(&named) || !words.ends_with("both answers are its recorded outcome, and the wall holds one act for it.") {
        return Err(Failure::unequal("the outcome of check 4 and the act it names", &("passed", founding), check).within(run));
    }
    Ok(())
}

#[test]
fn correct_a_command_sent_twice_is_answered_once_and_the_wall_holds_one_act() -> Result<(), Failure> {
    let server = Server::start()?;
    let client = Client::found(&server)?;
    let before = client.acts(&server)?;
    let alone = [client.founding.to_string()];
    if before != alone {
        return Err(Failure::unequal("the wall's acts before the run, the founding act alone", &alone, &before));
    }
    let checks = client.readiness(&server)?;
    sent_twice_passed(&checks, client.founding, "the first run")?;
    let after = client.acts(&server)?;
    if after != before {
        return Err(Failure::unequal("the wall's acts after the first run", &before, &after));
    }
    let again = client.readiness(&server)?;
    sent_twice_passed(&again, client.founding, "the second run")?;
    let last = client.acts(&server)?;
    if last != before {
        return Err(Failure::unequal("the wall's acts after the second run", &before, &last));
    }
    Ok(())
}
