//! The sealer as a running process (ADR 0004; design.md E5): the front's binary and the sealer's binary (`sreg-sealer`) start on the same
//! databases and the same head store, the sealer with its own seed in a file only it reads and the front with the sealer's public key. Nothing
//! here signs a head: a commit on a wall is signed by the running sealer, the front's head read then answers the signed head, and a wall
//! founded under a project after the sealer signed the project's head applies. Tests use no assert macro (clippy.toml): each returns
//! `Result<(), String>`.

use base::id::{self, Uuid};
use engine::command::Command;
use engine::kind_rules::declaring::Declaring;
use contract::founding::Founder;
use contract::place::{KeyIds, Place};
use contract::state::{self, STATE};
use contract::wire::{Asked, Environment, ProofBody, base64};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use std::time::Duration;
use support::database::Database;
use trigger::claim::{Claim, Custom, Received, Signer};
use trigger::key::{KeyNamed, OriginKey};

fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

/// A secret of 32 bytes from two issued ids.
fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// The head store credential file both binaries read, written from this test process's own `AWS_*` names, the box's MinIO.
/// A required name that is unset or empty is refused here, as the host program leaves it out and the engine refuses the file.
fn credential() -> Result<std::path::PathBuf, String> {
    let path = std::env::temp_dir().join(format!("sreg-sealer-run-{}.credential", id::issue()));
    let mut text = String::new();
    for name in ["AWS_ACCESS_KEY_ID", "AWS_SECRET_ACCESS_KEY", "AWS_REGION"] {
        let value = std::env::var(name).map_err(|why| format!("the test's {name}: {why}"))?;
        if value.is_empty() {
            return Err(format!("the test's {name} is empty"));
        }
        text.push_str(name);
        text.push('=');
        text.push_str(&value);
        text.push('\n');
    }
    for name in ["AWS_SESSION_TOKEN", "AWS_ENDPOINT_URL"] {
        if let Ok(value) = std::env::var(name)
            && !value.is_empty()
        {
            text.push_str(name);
            text.push('=');
            text.push_str(&value);
            text.push('\n');
        }
    }
    std::fs::write(&path, text).map_err(|failed| format!("the credential file: {failed}"))?;
    Ok(path)
}

/// One HTTP reply: its status and its JSON.
#[derive(Debug)]
struct Reply {
    status: u16,
    body: Value,
}

impl Reply {
    fn text(&self, field: &str, what: &str) -> Result<String, String> {
        if self.status != 200 {
            return Err(format!("{what}: want 200, got {self:?}"));
        }
        self.body.get(field).and_then(Value::as_str).map(String::from).ok_or_else(|| format!("{what}: no text {field} in {self:?}"))
    }
}

/// The front's binary and the sealer's, on fresh databases and one head store; both are killed, then the databases dropped, when the test
/// ends, and the sealer's seed file with them.
struct Stack {
    front: Child,
    sealer: Child,
    address: String,
    portal: Vec<u8>,
    files: Vec<std::path::PathBuf>,
    _sandbox: Database,
    _live: Database,
    _keys: Database,
}

impl Drop for Stack {
    fn drop(&mut self) {
        let _killed = self.front.kill();
        let _waited = self.front.wait();
        let _sealer_killed = self.sealer.kill();
        let _sealer_waited = self.sealer.wait();
        for file in &self.files {
            let _removed = std::fs::remove_file(file);
        }
    }
}

impl Stack {
    fn start() -> Result<Self, String> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal).map_err(shown)?.public();
        let seed: [u8; 32] = secret().try_into().map_err(|drawn: Vec<u8>| format!("a seed of {} bytes", drawn.len()))?;
        let public = sealer::signing::Sealer::for_wall(Uuid::nil(), seed).key().to_bytes();
        let seed_file = std::env::temp_dir().join(format!("sreg-sealer-run-{}.seed", id::issue()));
        let key_file = std::env::temp_dir().join(format!("sreg-sealer-run-{}.key", id::issue()));
        let credential_file = credential()?;
        std::fs::write(&seed_file, seed).map_err(shown)?;
        std::fs::write(&key_file, public).map_err(shown)?;
        let files = vec![seed_file.clone(), key_file.clone(), credential_file.clone()];
        let sealer = std::process::Command::new(env!("CARGO_BIN_EXE_sreg-sealer"))
            .env("HEAD_STORE_RETENTION_DAYS", "1")
            .env("HEAD_STORE_SEALER_SEED_FILE", &seed_file)
            .env("HEAD_STORE_CREDENTIAL_FILE", &credential_file)
            .env("SREG_SEALER_INTERVAL_MS", "200")
            .env("SREG_SANDBOX_URL", sandbox.url())
            .env("SREG_LIVE_URL", live.url())
            .env("SREG_KEYS_URL", keys.url())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(shown)?;
        let mut front = std::process::Command::new(env!("CARGO_BIN_EXE_sreg-front"))
            .env("HEAD_STORE_RETENTION_DAYS", "1")
            .env("HEAD_STORE_SEALER_KEY_FILE", &key_file)
            .env("HEAD_STORE_CREDENTIAL_FILE", &credential_file)
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", sandbox.url())
            .env("SREG_LIVE_URL", live.url())
            .env("SREG_KEYS_URL", keys.url())
            .env("SREG_PORTAL_KEY", base64(&portal_key.bytes()))
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(shown)?;
        let stdout = front.stdout.take().ok_or_else(|| String::from("the front has no stdout"))?;
        let mut line = String::new();
        let _read = BufReader::new(stdout).read_line(&mut line).map_err(shown)?;
        let address = line.trim().strip_prefix("listening ").ok_or_else(|| format!("the front did not listen: {line:?}"))?.to_owned();
        Ok(Self { front, sealer, address, portal, files, _sandbox: sandbox, _live: live, _keys: keys })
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

    /// A platform request signed by the portal: its body as the proof's hash covers it.
    fn platform(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Reply, String> {
        let proof = support::project::Portal::of(&self.send("GET", "/v1/platform", None, None)?.body, &self.portal)?.proof(method, path, body)?;
        self.send(method, path, Some(&proof), body)
    }

    /// A wall issued by the front in `environment`.
    fn issued(&self, environment: Environment) -> Result<Uuid, String> {
        let issued = self.platform("POST", "/v1/walls", Some(&json!({"environment": environment})))?;
        id::parse(&issued.text("wall", "a wall issued")?).map_err(shown)
    }

    /// The reply of `ask` once it answers 200: the sealer signs a commit a little after it is made, so the ask is made again until it holds, for
    /// at most 60 seconds. Its last reply is the failure when it never does.
    fn eventually(&self, what: &str, ask: impl Fn() -> Result<Reply, String>) -> Result<Reply, String> {
        let mut last = ask()?;
        for _again in 0..120 {
            if last.status == 200 {
                return Ok(last);
            }
            std::thread::sleep(Duration::from_millis(500));
            last = ask()?;
        }
        Err(format!("{what}: the running sealer signed nothing in 60 seconds, the last answer {last:?}"))
    }
}

/// A wall of a developer and the key the developer signs with there.
struct Wall {
    wall: Uuid,
    place: Place,
    secret: Vec<u8>,
}

/// A wall made here and its founding as the wire carries it, not yet sent.
struct Founding {
    wall: Wall,
    body: Value,
}

impl Wall {
    /// The founding of the issued `wall` as its own project.
    fn own(wall: Uuid) -> Result<Founding, String> {
        Self::made(wall, Founder::of(wall).map_err(shown)?)
    }

    /// The founding of the issued `wall` under `project`, whose declaring act of its Agent kind is `declaring`.
    fn under(wall: Uuid, project: &Self, declaring: &Declaring) -> Result<Founding, String> {
        Self::made(wall, Founder::under(wall, project.wall, declaring.clone()).map_err(shown)?)
    }

    fn made(wall: Uuid, founder: Founder) -> Result<Founding, String> {
        let place = Place::new(wall, KeyIds::new(id::issue(), id::issue(), founder.agent()), id::issue());
        let made = Self { wall, place: place.clone(), secret: secret() };
        let command = founder.command(made.signer()?, "founds the wall", &[state::declared(STATE).map_err(shown)?]).map_err(shown)?;
        let ids = place.key();
        let body = json!({
            "wall": wall.to_string(),
            "command": base64(&Command::encode(&command).map_err(shown)?),
            "key": {
                "origin": ids.named(KeyNamed::Origin).to_string(),
                "id": ids.named(KeyNamed::Id).to_string(),
                "agent": ids.named(KeyNamed::Agent).to_string(),
                "public": base64(&made.key(&place)?.public().bytes()),
            },
        });
        Ok(Founding { wall: made, body })
    }

    fn key(&self, place: &Place) -> Result<OriginKey, String> {
        let ids = place.key();
        OriginKey::new(|named| ids.named(named), &self.secret).map_err(shown)
    }

    fn signer(&self) -> Result<Signer, String> {
        self.place.signer(self.key(&self.place)?, id::issue()).map_err(shown)
    }

    /// The proof of a read over `hash`, signed now by the wall's key.
    fn proof(&self, hash: [u8; 32]) -> Result<Received, String> {
        let key = self.key(&self.place)?;
        let made = id::issue();
        Claim::new(&key, |name| self.place.named(made, name), hash, Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)
    }

    /// The project's declaring act of its Agent kind, as the wall sealed it, read from the front once the running sealer signed it.
    fn declaring(&self, stack: &Stack) -> Result<Declaring, String> {
        let read = stack.eventually("the project's declaring act", || {
            let proof = ProofBody::shown(&self.proof(Asked::Declaring.named(self.wall, "Agent").map_err(shown)?)?);
            stack.send("GET", &format!("/v1/walls/{}/kinds/Agent/declaring", self.wall), Some(&proof), None)
        })?;
        let encoded = read.text("encoded", "the project's declaring act")?;
        Declaring::decode(&contract::wire::bytes(&encoded).map_err(shown)?).map_err(shown)
    }
}

/// A developer and a product whose project wall the request founded.
struct Made {
    developer: Uuid,
    product: Uuid,
    project: Wall,
}

impl Made {
    fn started(stack: &Stack) -> Result<Self, String> {
        let started = stack.platform("POST", "/v1/platform/developer", Some(&json!({"account": "dev@example.test", "organization": "Notes Inc"})))?;
        let developer = id::parse(&started.text("developer", "the developer started")?).map_err(shown)?;
        let organization = id::parse(&started.text("organization", "the developer started")?).map_err(shown)?;
        let wall = stack.issued(Environment::Live)?;
        let founding = Wall::own(wall)?;
        let body = json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "Notes", "project": founding.body});
        let made = stack.platform("POST", "/v1/platform/products", Some(&body))?;
        let product = id::parse(&made.text("product", "the product made")?).map_err(shown)?;
        Ok(Self { developer, product, project: founding.wall })
    }
}

/// A commit on a wall is signed by the running sealer: the project wall's founding is its first commit, and the front's head read answers
/// the signed head at number 1, which it holds only after the sealer wrote it.
#[test]
fn correct_a_commit_is_signed_by_the_running_sealer_and_the_front_answers_its_head() -> Result<(), String> {
    let stack = Stack::start()?;
    let made = Made::started(&stack)?;
    let head = stack.eventually("the project wall's head at 1", || {
        let proof = ProofBody::shown(&made.project.proof(Asked::Heads.numbered(made.project.wall, 1).map_err(shown)?)?);
        stack.send("GET", &format!("/v1/walls/{}/heads/1", made.project.wall), Some(&proof), None)
    })?;
    let signature = head.text("signature", "the signed head")?;
    if signature.is_empty() {
        return Err(format!("want a signature on the head, got {head:?}"));
    }
    Ok(())
}

/// A wall founded under a project after the sealer signed the project's head applies: the sandbox wall by `/members` and the live wall by
/// `/live`, each answering 200 and naming its wall.
#[test]
fn correct_walls_founded_under_a_project_after_the_sealer_signed_its_head_apply() -> Result<(), String> {
    let stack = Stack::start()?;
    let made = Made::started(&stack)?;
    let declaring = made.project.declaring(&stack)?;
    let sandbox = Wall::under(stack.issued(Environment::Sandbox)?, &made.project, &declaring)?;
    let joined = stack.platform("POST", &format!("/v1/platform/products/{}/members", made.product), Some(&json!({"developer": made.developer.to_string(), "sandbox": sandbox.body})))?;
    if joined.text("sandbox_wall", "the sandbox wall founded")? != sandbox.wall.wall.to_string() {
        return Err(format!("want the sandbox wall named, got {joined:?}"));
    }
    let live = Wall::under(stack.issued(Environment::Live)?, &made.project, &declaring)?;
    let stated = stack.platform("POST", &format!("/v1/platform/products/{}/live", made.product), Some(&json!({"developer": made.developer.to_string(), "live": live.body})))?;
    if stated.text("live_wall", "the live wall founded")? != live.wall.wall.to_string() {
        return Err(format!("want the live wall named, got {stated:?}"));
    }
    Ok(())
}
