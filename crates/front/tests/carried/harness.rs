//! What the carried-ids tests stand on: the databases and the head store a front runs on, which outlive each front, the front's binary
//! started on them any number of times (and a second set of them for a second front), the portal's signed platform requests, the rows
//! of the platform wall read through a second engine, and the developer's key as the SDK makes it. It is the restart test crate's
//! harness (tests/restart/harness.rs) with a request signed apart from its sending, a front that can be killed, and the platform wall's
//! rows read; a test crate shares no file with another, so it is its own file.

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
use record::start::Start;
use sealer::s3::{S3Heads, Trust};
use sealer::signing::Outcome;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use std::sync::Arc;
use store::record::start::StartColumn;
use store::stored::Cell;
use support::database::Database;
use trigger::claim::{Claim, Custom, Received, Signer};
use trigger::key::OriginKey;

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

    /// The reply must be a 200 with this field holding an id: the id.
    pub(crate) fn id(&self, field: &str, what: &str) -> Result<Uuid, String> {
        id::parse(&self.text(field, what)?).map_err(shown)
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

/// The databases, the head store's file and the portal's secret a front runs on, all of which outlive each front that runs on them.
pub(crate) struct Stores {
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
    pub(crate) fn create() -> Result<Self, String> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-carried-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(shown)?;
        Ok(Self { sandbox, live, keys, sealer_key, environment, portal: secret() })
    }

    fn url_of(&self, environment: Environment) -> &str {
        match environment {
            Environment::Sandbox => self.sandbox.url(),
            Environment::Live => self.live.url(),
        }
    }

    /// The ids of the units of the kind `kind` that `wall`, which the live database holds, states, read through a second engine as the
    /// writer holds them.
    pub(crate) fn units(&self, wall: Uuid, kind: &str) -> Result<Vec<Uuid>, String> {
        let url = self.url_of(Environment::Live);
        support::project::run(async {
            let walls = self.reopened(url).await?;
            let opened = walls.reopen_all(&Clock::System).await.map_err(shown)?;
            let held = opened.iter().find(|each| each.wall() == wall).ok_or_else(|| format!("the wall {wall} is not among the walls the database founded"))?;
            let asked = Select::<Start<Marked>>::of().map_err(shown)?.equals(StartColumn::Kind, Cell::Text(String::from(kind)));
            let starts: Vec<Start<Marked>> = walls.select(held.writer().map_err(shown)?, &asked).await.map_err(shown)?;
            let mut units: Vec<Uuid> = starts.iter().map(Start::unit).collect();
            units.sort();
            Ok(units)
        })
    }

    /// How many nodes of the kind Membership `wall`, which the live database holds, has begun (the founding's own nodes are of other kinds).
    pub(crate) fn nodes(&self, wall: Uuid) -> Result<usize, String> {
        let url = self.url_of(Environment::Live);
        support::project::run(async {
            let walls = self.reopened(url).await?;
            let opened = walls.reopen_all(&Clock::System).await.map_err(shown)?;
            let held = opened.iter().find(|each| each.wall() == wall).ok_or_else(|| format!("the wall {wall} is not among the walls the database founded"))?;
            let headers: Vec<node::Header<Marked>> = walls.select(held.writer().map_err(shown)?, &Select::<node::Header<Marked>>::of().map_err(shown)?).await.map_err(shown)?;
            Ok(headers.iter().filter(|header| header.under().name() == "Membership").count())
        })
    }

    /// The engine over the database at `url`, with the head store and the key service of these stores.
    async fn reopened(&self, url: &str) -> Result<Walls, String> {
        let sealer = support::project::sealer();
        let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(shown)?;
        let trust = Trust::from_env().map_err(shown)?;
        let reader = S3Heads::connect(sealer.key(), bucket, 1, &trust).await.map_err(shown)?;
        let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(self.keys.url(), 2).await.map_err(shown)?);
        Walls::connect(url, 2, service, Anchor::new(Arc::new(reader), sealer.key())).await.map_err(shown)
    }
}

/// The front's binary on `Stores`, killed when dropped.
pub(crate) struct Server<'a> {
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

/// One request over its own connection: `proof` goes in the `jowgik-proof` header, `body` as JSON.
fn exchange(address: &str, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, String> {
    let mut stream = TcpStream::connect(address).map_err(shown)?;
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

/// A platform request the portal has signed, not yet sent: it can be sent from another thread, or after the front it names is killed.
pub(crate) struct Signed {
    address: String,
    method: String,
    path: String,
    proof: Value,
    body: Option<Value>,
}

impl Signed {
    /// Sends the request.
    pub(crate) fn send(&self) -> Result<Reply, String> {
        exchange(&self.address, &self.method, &self.path, Some(&self.proof), self.body.as_ref())
    }
}

impl<'a> Server<'a> {
    pub(crate) fn start(stores: &'a Stores) -> Result<Self, String> {
        let portal_key = OriginKey::new(|_named| id::issue(), &stores.portal).map_err(shown)?.public();
        let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_sreg-front"))
            .envs(stores.environment.clone())
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", stores.sandbox.url())
            .env("SREG_LIVE_URL", stores.live.url())
            .env("SREG_KEYS_URL", stores.keys.url())
            .env("SREG_PORTAL_KEY", base64(&portal_key.bytes()))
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

    /// The front stopped at once, as a crash stops it: no request it was serving is finished.
    pub(crate) fn kill(&mut self) -> Result<(), String> {
        self.child.kill().map_err(shown)?;
        let _status = self.child.wait().map_err(shown)?;
        Ok(())
    }

    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, `body` as JSON.
    pub(crate) fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, String> {
        exchange(&self.address, method, path, proof, body)
    }

    /// The platform wall's place and the portal's key as it signs there, read from the front now.
    fn portal(&self) -> Result<(Place, OriginKey), String> {
        let shown_platform = self.send("GET", "/v1/platform", None, None)?;
        let ids = |field: &str| -> Result<Uuid, String> { id::parse(&shown_platform.text(field, "the platform wall")?).map_err(shown) };
        let (wall, origin, key, agent, action) = (ids("wall")?, ids("origin")?, ids("key")?, ids("agent")?, ids("action")?);
        let place = Place::new(wall, KeyIds::new(origin, key, agent), action);
        let signing = OriginKey::new(|named| place.key().named(named), &self.stores.portal).map_err(shown)?;
        Ok((place, signing))
    }

    /// The platform wall the front shows.
    pub(crate) fn platform_wall(&self) -> Result<Uuid, String> {
        Ok(self.portal()?.0.wall())
    }

    /// A claim of the portal over `hash`, signed now.
    fn portal_proof(&self, hash: [u8; 32]) -> Result<Received, String> {
        let (place, signing) = self.portal()?;
        let made = id::issue();
        Claim::new(&signing, |name| place.named(made, name), hash, Custom::Absent).map_err(shown)?.sign(&signing).map_err(shown)
    }

    /// A platform request signed by the portal and kept to send: its body as the proof's hash covers it.
    pub(crate) fn signed(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Signed, String> {
        let proof = support::project::Portal::of(&self.send("GET", "/v1/platform", None, None)?.body, &self.stores.portal)?.proof(method, path, body)?;
        Ok(Signed { address: self.address.clone(), method: method.to_owned(), path: path.to_owned(), proof, body: body.cloned() })
    }

    /// A platform request signed by the portal and sent.
    pub(crate) fn platform(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Reply, String> {
        self.signed(method, path, body)?.send()
    }

    /// The portal's word that a second factor was passed at `at` microseconds, for an act on `wall`.
    pub(crate) fn factor(&self, wall: Uuid, at: i64) -> Result<Value, String> {
        let received = self.portal_proof(Factor::hash(wall, at).map_err(shown)?)?;
        Ok(json!({"at": at, "proof": ProofBody::shown(&received)}))
    }

    /// The chain of `wall`, which `environment`'s database holds, signed by the sealer this test is and written to the head store, as the
    /// separate sealer does (design.md E5).
    pub(crate) fn seal(&self, wall: Uuid, environment: Environment) -> Result<usize, String> {
        let url = self.stores.url_of(environment);
        support::project::run(async {
            let sealer = support::project::sealer();
            let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(shown)?;
            let trust = Trust::from_env().map_err(shown)?;
            let mut store = S3Heads::connect(sealer.key(), bucket, 1, &trust).await.map_err(shown)?;
            let walls = self.stores.reopened(url).await?;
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

/// The proof of a place read: a claim of the secret's key on the secret's wall, which names the key's id as its agent, as the SDK does
/// before it knows the agent (the place route is what answers it).
fn place_proof(secret: &Secret) -> Result<Value, String> {
    let agent = secret.key();
    let place = Place::new(secret.wall(), KeyIds::new(secret.origin(), secret.key(), agent), id::issue());
    let key = secret.signing(agent).map_err(shown)?;
    let made = id::issue();
    let hash = Asked::Place.hash(secret.key()).map_err(shown)?;
    let received = Claim::new(&key, |name| place.named(made, name), hash, Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)?;
    Ok(ProofBody::shown(&received))
}

/// A developer's key: its secret and where it signs, as the front's place answer gave it.
pub(crate) struct Developer {
    secret: Secret,
    pub(crate) project: Where,
    pub(crate) environment: Option<Where>,
}

impl Developer {
    /// The key of the secret's text, its places asked of the front by a client that has never asked it before.
    pub(crate) fn of(server: &Server<'_>, text: &str) -> Result<Self, String> {
        let secret = Secret::parse(text).map_err(shown)?;
        let proof = place_proof(&secret)?;
        let placed = server.send("GET", &format!("/v1/keys/{}/place", secret.key()), Some(&proof), None)?;
        let project = Where::of(placed.object("project", "the key's place")?)?;
        let environment = placed.body.get("environment_wall").map(Where::of).transpose()?;
        Ok(Self { secret, project, environment })
    }

    /// Where the key signs on its environment's wall.
    pub(crate) fn wall(&self) -> Result<Where, String> {
        self.environment.clone().ok_or_else(|| String::from("the key's environment wall is not founded"))
    }

    /// The signer of one command at `at`.
    pub(crate) fn signer(&self, at: Where) -> Result<Signer, String> {
        let place = Place::new(at.wall, KeyIds::new(self.secret.origin(), self.secret.key(), at.agent), id::issue());
        place.signer(self.secret.signing(at.agent).map_err(shown)?, id::issue()).map_err(shown)
    }

    /// An act of `command` posted to the wall `at`, in the old form: the engine's stored bytes of the signed command.
    pub(crate) fn act(&self, server: &Server<'_>, at: Where, command: &Command) -> Result<Reply, String> {
        server.send("POST", &format!("/v1/walls/{}/acts", at.wall), None, Some(&json!({"command": base64(&Command::encode(command).map_err(shown)?)})))
    }
}
