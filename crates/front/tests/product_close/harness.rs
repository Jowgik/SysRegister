//! What the product delete tests stand on: the front's binary started on fresh databases with a head store the test is the sealer of, the
//! portal's signed platform requests, and a key signing as the SDK signs it: a secret the front showed, where it signs asked of the front
//! (`GET /v1/keys/{key}/place`), or a key the test made and founded a wall with. A test crate shares no file with another, so it is its own
//! file.

use base::id::{self, Uuid};
use contract::place::{KeyIds, Place};
use contract::wire::{Asked, Environment, ProofBody, base64};
use engine::command::{Command, Starting};
use engine::keys::{KeyService, KeyStore};
use engine::walls::{Anchor, Walls};
use engine::writer::Clock;
use sealer::s3::{S3Heads, Trust};
use sealer::signing::Outcome;
use serde_json::{Value, json};
use serve::keys::Secret;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use std::sync::Arc;
use support::database::Database;
use trigger::claim::{Claim, Custom, Signer};
use trigger::key::OriginKey;

/// A refusal or a failure as the text a test returns.
pub(crate) fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

/// A secret of 32 bytes from two issued ids.
pub(crate) fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// One HTTP reply: its status and its JSON.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Reply {
    pub(crate) status: u16,
    pub(crate) body: Value,
}

impl Reply {
    /// The reply must have this status and this code.
    pub(crate) fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), String> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) {
            Ok(())
        } else {
            Err(format!("{what}: want {status} {code}, got {self:?}"))
        }
    }

    /// The reply must be a 200 with this text field: the field's text.
    pub(crate) fn text(&self, field: &str, what: &str) -> Result<String, String> {
        if self.status != 200 {
            return Err(format!("{what}: want 200, got {self:?}"));
        }
        self.body.get(field).and_then(Value::as_str).map(String::from).ok_or_else(|| format!("{what}: no text {field} in {self:?}"))
    }

    /// The reply must be an applied act.
    pub(crate) fn applied(&self, what: &str) -> Result<(), String> {
        if self.status == 200 && self.body.get("outcome").and_then(Value::as_str) == Some("applied") { Ok(()) } else { Err(format!("{what}: want applied, got {self:?}")) }
    }
}

/// The front's binary, started on fresh databases and a head store read under the key of the sealer this test is, with the portal's key;
/// it is killed, then its databases dropped, when the test ends.
pub(crate) struct Server {
    child: Child,
    address: String,
    sealer_key: std::path::PathBuf,
    portal: Vec<u8>,
    sandbox: Database,
    live: Database,
    keys: Database,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _killed = self.child.kill();
        let _waited = self.child.wait();
        let _removed = std::fs::remove_file(&self.sealer_key);
    }
}

impl Server {
    pub(crate) fn start() -> Result<Self, String> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal).map_err(shown)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-product-close-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(shown)?;
        let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_sreg-front"))
            .envs(environment)
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", sandbox.url())
            .env("SREG_LIVE_URL", live.url())
            .env("SREG_KEYS_URL", keys.url())
            .env("SREG_PORTAL_KEY", base64(&portal_key.bytes()))
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(shown)?;
        let stdout = child.stdout.take().ok_or_else(|| String::from("the front has no stdout"))?;
        let mut line = String::new();
        let _read = BufReader::new(stdout).read_line(&mut line).map_err(shown)?;
        let address = line.trim().strip_prefix("listening ").ok_or_else(|| format!("the front did not listen: {line:?}"))?.to_owned();
        Ok(Self { child, address, sealer_key, portal, sandbox, live, keys })
    }

    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, `body` as JSON.
    pub(crate) fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, String> {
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
    pub(crate) fn platform(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Reply, String> {
        let proof = support::project::Portal::of(&self.send("GET", "/v1/platform", None, None)?.body, &self.portal)?.proof(method, path, body)?;
        self.send(method, path, Some(&proof), body)
    }

    /// The chain of `wall`, which `environment`'s database holds, signed by the sealer this test is and written to the head store, as the
    /// separate sealer does (design.md E5), so a wall can be founded under it.
    pub(crate) fn seal(&self, wall: Uuid, environment: Environment) -> Result<usize, String> {
        let url = match environment {
            Environment::Sandbox => self.sandbox.url(),
            Environment::Live => self.live.url(),
        };
        support::project::run(async {
            let sealer = support::project::sealer();
            let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(shown)?;
            let trust = Trust::from_env().map_err(shown)?;
            let mut store = S3Heads::connect(sealer.key(), bucket.clone(), 1, &trust).await.map_err(shown)?;
            let reader = S3Heads::connect(sealer.key(), bucket, 1, &trust).await.map_err(shown)?;
            let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(self.keys.url(), 2).await.map_err(shown)?);
            let walls = Walls::connect(url, 2, service, Anchor::new(Arc::new(reader), sealer.key())).await.map_err(shown)?;
            let reopened = walls.reopen_all(&Clock::System).await.map_err(shown)?;
            let opened = reopened.iter().find(|each| each.wall() == wall).ok_or_else(|| format!("the wall {wall} is not among the walls the database founded"))?;
            let chain = walls.stored_chain(opened.writer().map_err(shown)?).await.map_err(shown)?;
            match sealer.seal_log(chain, &mut store).await.map_err(shown)? {
                Outcome::Signed(written) => Ok(written),
                Outcome::Withheld(report) => Err(format!("the sealer withheld the chain of {wall}: {report:?}")),
            }
        })
    }

    /// A wall issued by the front in `environment`.
    pub(crate) fn issued(&self, environment: Environment) -> Result<Uuid, String> {
        let issued = self.platform("POST", "/v1/walls", Some(&json!({"environment": environment})))?;
        id::parse(&issued.text("wall", "a wall issued")?).map_err(shown)
    }
}

/// A wall and the first agent a key's claims name there.
#[derive(Debug, Clone)]
pub(crate) struct Where {
    pub(crate) wall: Uuid,
    pub(crate) agent: Uuid,
}

impl Where {
    /// A place the front's answer names: an object of `wall` and `agent`.
    fn of(named: &Value) -> Result<Self, String> {
        let field = |name: &str| -> Result<Uuid, String> { named.get(name).and_then(Value::as_str).ok_or_else(|| format!("no {name} in {named}")).and_then(|text| id::parse(text).map_err(shown)) };
        Ok(Self { wall: field("wall")?, agent: field("agent")? })
    }
}

/// Whose seed a key signs with: a secret the front showed, or a seed the test drew under ids it chose.
enum Seed {
    /// A secret the front showed once.
    Shown(Secret),
    /// A seed drawn here, under the origin and the key id the test chose.
    Drawn { origin: Uuid, key: Uuid, seed: Vec<u8> },
}

/// A key that signs acts, and where it signs.
pub(crate) struct Signing {
    seed: Seed,
    /// Where it signs on the project wall.
    pub(crate) project: Where,
    /// Where it signs on its environment's wall, when that wall holds it.
    environment: Option<Where>,
}

impl Signing {
    /// The key of the secret's text, its places asked of the front. A place read the front refuses is the error, its reply shown.
    pub(crate) fn placed(server: &Server, text: &str) -> Result<Self, String> {
        let secret = Secret::parse(text).map_err(shown)?;
        let agent = secret.key();
        let place = Place::new(secret.wall(), KeyIds::new(secret.origin(), secret.key(), agent), id::issue());
        let key = secret.signing(agent).map_err(shown)?;
        let made = id::issue();
        let hash = Asked::Place.hash(secret.key()).map_err(shown)?;
        let received = Claim::new(&key, |name| place.named(made, name), hash, Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)?;
        let placed = server.send("GET", &format!("/v1/keys/{}/place", secret.key()), Some(&ProofBody::shown(&received)), None)?;
        if placed.status != 200 {
            return Err(format!("the key's place: {placed:?}"));
        }
        let project = Where::of(placed.body.get("project").ok_or_else(|| format!("no project in {placed:?}"))?)?;
        let environment = placed.body.get("environment_wall").map(Where::of).transpose()?;
        Ok(Self { seed: Seed::Shown(secret), project, environment })
    }

    /// A key of `seed`, drawn here under `origin` and `key`, that signs at `project`, the wall it founded.
    pub(crate) const fn drawn(origin: Uuid, key: Uuid, seed: Vec<u8>, project: Where) -> Self {
        Self { seed: Seed::Drawn { origin, key, seed }, project, environment: None }
    }

    /// Where the key signs on its environment's wall.
    pub(crate) fn wall(&self) -> Result<Where, String> {
        self.environment.clone().ok_or_else(|| String::from("the key's environment wall is not founded"))
    }

    /// The signer of one command at `at`.
    fn signer(&self, at: Where) -> Result<Signer, String> {
        match &self.seed {
            Seed::Shown(secret) => {
                let place = Place::new(at.wall, KeyIds::new(secret.origin(), secret.key(), at.agent), id::issue());
                place.signer(secret.signing(at.agent).map_err(shown)?, id::issue()).map_err(shown)
            }
            Seed::Drawn { origin, key, seed } => {
                let place = Place::new(at.wall, KeyIds::new(*origin, *key, at.agent), id::issue());
                let signing = OriginKey::new(|named| place.key().named(named), seed).map_err(shown)?;
                place.signer(signing, id::issue()).map_err(shown)
            }
        }
    }

    /// A unit of the project's Agent kind started at `at`, signed by this key: the act's reply. Every wall of a product carries the
    /// project's Agent kind, so the one start serves the project wall and the walls under it.
    pub(crate) fn starts(&self, server: &Server, at: Where, project: Uuid) -> Result<Reply, String> {
        let kind = contract::founding::Founder::agent_kind(project).map_err(shown)?;
        let starting = Starting::of_version(&kind).map_err(shown)?.stating(contract::state::State::Active.stated().map_err(shown)?);
        let command = Command::new(self.signer(at.clone())?, String::from("starts a unit"), Vec::new()).map_err(shown)?.starting(starting);
        server.send("POST", &format!("/v1/walls/{}/acts", at.wall), None, Some(&json!({"command": base64(&Command::encode(&command).map_err(shown)?)})))
    }
}
