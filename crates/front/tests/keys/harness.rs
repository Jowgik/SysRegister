//! What the tests of the developer's keys stand on: the front's binary started on fresh databases with a head store the test is the
//! sealer of, the portal's signed platform requests and second factors, and the developer, a key made from its secret as the SDK makes
//! it: the secret's text read (`serve::keys::Secret`), where it signs asked of the front once (`GET /v1/keys/{key}/place`), and every
//! claim signed from then on. It holds the portal's secret, as the dev_layer harness does, and is its own file for the same reason: a
//! test crate shares no file with another.

use base::id::{self, Uuid};
use base::mark::Read as Marked;
use engine::command::Command;
use engine::keys::{KeyService, KeyStore};
use engine::read::Read as Select;
use engine::walls::{Anchor, Walls};
use engine::writer::Clock;
use serve::keys::Secret;
use contract::place::{KeyIds, Place};
use contract::wire::{Asked, Environment, Factor, ProofBody, base64};
use sealer::s3::{S3Heads, Trust};
use sealer::signing::Outcome;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use std::sync::Arc;
use support::database::Database;
use trigger::claim::{Claim, Custom, Received, Signer};
use trigger::key::{KeyEndRow, KeyRow, KeySet, OriginKey};

/// A refusal or a failure as the text a test returns.
pub(crate) fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

/// A secret of 32 bytes from two issued ids.
fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// The front's time in microseconds, read from an id issued now.
pub(crate) fn now() -> Result<i64, String> {
    id::micros(id::issue()).map_err(shown)
}

/// One HTTP reply: its status and its JSON.
#[derive(Debug)]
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

    /// The reply must be an applied act: its transaction.
    pub(crate) fn applied(&self, what: &str) -> Result<Uuid, String> {
        if self.status == 200 && self.body.get("outcome").and_then(Value::as_str) == Some("applied") {
            self.body.get("transaction").and_then(Value::as_str).ok_or_else(|| format!("{what}: no transaction in {self:?}")).and_then(|text| id::parse(text).map_err(shown))
        } else {
            Err(format!("{what}: want applied, got {self:?}"))
        }
    }

    /// The reply must be a 200 with this field holding an object: the object.
    pub(crate) fn object(&self, field: &str, what: &str) -> Result<&Value, String> {
        if self.status != 200 {
            return Err(format!("{what}: want 200, got {self:?}"));
        }
        self.body.get(field).filter(|held| held.is_object()).ok_or_else(|| format!("{what}: no object {field} in {self:?}"))
    }
}

/// The key rows of one wall as its database holds them: the id of every key begun, and the key set the writer proves against.
#[derive(Debug)]
pub(crate) struct Rows {
    pub(crate) begun: Vec<Uuid>,
    pub(crate) set: KeySet,
}

/// The front's binary, started on fresh databases and a head store read under the key of the sealer this test holds, with the portal's
/// key; it is killed, then its databases dropped, when the test ends.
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
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-keys-{}.key", id::issue()));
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

    /// The platform wall's place and the portal's key as it signs there.
    fn portal(&self) -> Result<(Place, OriginKey), String> {
        let shown_platform = self.send("GET", "/v1/platform", None, None)?;
        let ids = |field: &str| -> Result<Uuid, String> { id::parse(&shown_platform.text(field, "the platform wall")?).map_err(shown) };
        let (wall, origin, key, agent, action) = (ids("wall")?, ids("origin")?, ids("key")?, ids("agent")?, ids("action")?);
        let place = Place::new(wall, KeyIds::new(origin, key, agent), action);
        let signing = OriginKey::new(|named| place.key().named(named), &self.portal).map_err(shown)?;
        Ok((place, signing))
    }

    /// A claim of the portal over `hash`, signed now.
    fn portal_proof(&self, hash: [u8; 32]) -> Result<Received, String> {
        let (place, signing) = self.portal()?;
        let made = id::issue();
        Claim::new(&signing, |name| place.named(made, name), hash, Custom::Absent).map_err(shown)?.sign(&signing).map_err(shown)
    }

    /// A platform request signed by the portal: its body as the proof's hash covers it.
    pub(crate) fn platform(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Reply, String> {
        let proof = support::project::Portal::of(&self.send("GET", "/v1/platform", None, None)?.body, &self.portal)?.proof(method, path, body)?;
        self.send(method, path, Some(&proof), body)
    }

    /// The portal's word that a second factor was passed at `at` microseconds, for an act on `wall`.
    pub(crate) fn factor(&self, wall: Uuid, at: i64) -> Result<Value, String> {
        let received = self.portal_proof(Factor::hash(wall, at).map_err(shown)?)?;
        Ok(json!({"at": at, "proof": ProofBody::shown(&received)}))
    }

    /// The chain of `wall`, which `environment`'s database holds, signed by the sealer this test is and written to the head store, as the
    /// separate sealer does (design.md E5): its blocks read through a second engine, each head written once.
    pub(crate) fn seal(&self, wall: Uuid, environment: Environment) -> Result<usize, String> {
        let url = self.url_of(environment);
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

    /// The key rows of `wall`, which `environment`'s database holds, read through a second engine as the writer holds them.
    pub(crate) fn rows(&self, wall: Uuid, environment: Environment) -> Result<Rows, String> {
        let url = self.url_of(environment);
        support::project::run(async {
            let sealer = support::project::sealer();
            let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(shown)?;
            let trust = Trust::from_env().map_err(shown)?;
            let reader = S3Heads::connect(sealer.key(), bucket, 1, &trust).await.map_err(shown)?;
            let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(self.keys.url(), 2).await.map_err(shown)?);
            let walls = Walls::connect(url, 2, service, Anchor::new(Arc::new(reader), sealer.key())).await.map_err(shown)?;
            let reopened = walls.reopen_all(&Clock::System).await.map_err(shown)?;
            let opened = reopened.iter().find(|each| each.wall() == wall).ok_or_else(|| format!("the wall {wall} is not among the walls the database founded"))?;
            let writer = opened.writer().map_err(shown)?;
            let rows: Vec<KeyRow<Marked>> = walls.select(writer, &Select::<KeyRow<Marked>>::of().map_err(shown)?).await.map_err(shown)?;
            let ends: Vec<KeyEndRow<Marked>> = walls.select(writer, &Select::<KeyEndRow<Marked>>::of().map_err(shown)?).await.map_err(shown)?;
            let set = KeySet::of(wall, &rows, &ends).map_err(shown)?;
            Ok(Rows { begun: rows.iter().map(|row| row.public().id()).collect(), set })
        })
    }

    fn url_of(&self, environment: Environment) -> &str {
        match environment {
            Environment::Sandbox => self.sandbox.url(),
            Environment::Live => self.live.url(),
        }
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

/// The proof of a place read: a claim of the secret's key on the secret's wall, which names the key's id as its agent, as the SDK does
/// before it knows the agent (the place route is what answers it).
pub(crate) fn place_proof(secret: &Secret) -> Result<Value, String> {
    let agent = secret.key();
    let place = Place::new(secret.wall(), KeyIds::new(secret.origin(), secret.key(), agent), id::issue());
    let key = secret.signing(agent).map_err(shown)?;
    let made = id::issue();
    let hash = Asked::Place.hash(secret.key()).map_err(shown)?;
    let received = Claim::new(&key, |name| place.named(made, name), hash, Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)?;
    Ok(ProofBody::shown(&received))
}

/// The place read of the secret `secret`: `GET /v1/keys/{key}/place`, signed by `signer`'s seed.
pub(crate) fn place_read(server: &Server, secret: &Secret, signer: &Secret) -> Result<Reply, String> {
    let proof = place_proof(signer)?;
    server.send("GET", &format!("/v1/keys/{}/place", secret.key()), Some(&proof), None)
}

/// A developer's key: its secret and where it signs, as the front's place answer gave it.
pub(crate) struct Developer {
    secret: Secret,
    pub(crate) project: Where,
    pub(crate) environment: Option<Where>,
}

impl Developer {
    /// The key of the secret's text, its places asked of the front.
    pub(crate) fn of(server: &Server, text: &str) -> Result<Self, String> {
        let secret = Secret::parse(text).map_err(shown)?;
        let placed = place_read(server, &secret, &secret)?;
        let project = Where::of(placed.object("project", "the key's place")?)?;
        let environment = placed.body.get("environment_wall").map(Where::of).transpose()?;
        Ok(Self { secret, project, environment })
    }

    /// The key's id.
    pub(crate) const fn key(&self) -> Uuid {
        self.secret.key()
    }

    /// Where the key signs on its environment's wall.
    pub(crate) fn wall(&self) -> Result<Where, String> {
        self.environment.clone().ok_or_else(|| String::from("the key's environment wall is not founded"))
    }

    fn place(&self, at: Where, action: Uuid) -> Place {
        Place::new(at.wall, KeyIds::new(self.secret.origin(), self.secret.key(), at.agent), action)
    }

    /// The signer of one command at `at`.
    pub(crate) fn signer(&self, at: Where) -> Result<Signer, String> {
        self.place(at.clone(), id::issue()).signer(self.secret.signing(at.agent).map_err(shown)?, id::issue()).map_err(shown)
    }

    /// The claim at `at` over `hash`, signed now, naming `action`.
    pub(crate) fn proof(&self, at: Where, hash: [u8; 32], action: Uuid) -> Result<Received, String> {
        let key = self.secret.signing(at.agent).map_err(shown)?;
        let (place, made) = (self.place(at, action), id::issue());
        Claim::new(&key, |name| place.named(made, name), hash, Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)
    }

    /// An act of `command` posted to the wall `at`, in the old form: the engine's stored bytes of the signed command.
    pub(crate) fn act(&self, server: &Server, at: Where, command: &Command) -> Result<Reply, String> {
        server.send("POST", &format!("/v1/walls/{}/acts", at.wall), None, Some(&json!({"command": base64(&Command::encode(command).map_err(shown)?)})))
    }

    /// An act of `command` posted to the wall `at` with the portal's word `factor` that a second factor was passed: a live key's act.
    pub(crate) fn act_factored(&self, server: &Server, at: Where, command: &Command, factor: Value) -> Result<Reply, String> {
        let sent = json!({"command": base64(&Command::encode(command).map_err(shown)?), "second_factor": factor});
        server.send("POST", &format!("/v1/walls/{}/acts", at.wall), None, Some(&sent))
    }
}
