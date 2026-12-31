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
use support::failure::Failure;
use trigger::claim::{Claim, Custom, Received, Signer};
use trigger::key::OriginKey;

/// A secret of 32 bytes from two issued ids.
fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// The front's time in microseconds, read from an id issued now.
pub(crate) fn now() -> Result<i64, Failure> {
    Ok(id::micros(id::issue())?)
}

/// One HTTP reply: its status and its JSON.
#[derive(Debug)]
pub(crate) struct Reply {
    pub(crate) status: u16,
    pub(crate) body: Value,
}

impl Reply {
    /// The reply must have this status and this code.
    pub(crate) fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), Failure> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) {
            Ok(())
        } else {
            Err(Failure::unequal("the refusal", &(status, code), self).within(what))
        }
    }

    /// The reply must be a 200 with this text field: the field's text.
    pub(crate) fn text(&self, field: &str, what: &str) -> Result<String, Failure> {
        if self.status != 200 {
            return Err(Failure::unequal("the status", &200, self).within(what));
        }
        self.body.get(field).and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing("text", self).within(field).within(what))
    }

    /// The reply must be a 200 with this field holding an id: the id.
    pub(crate) fn id(&self, field: &str, what: &str) -> Result<Uuid, Failure> {
        Ok(id::parse(&self.text(field, what)?)?)
    }

    /// The reply must be an applied act: its transaction.
    pub(crate) fn applied(&self, what: &str) -> Result<Uuid, Failure> {
        if self.status == 200 && self.body.get("outcome").and_then(Value::as_str) == Some("applied") {
            self.body.get("transaction").and_then(Value::as_str).ok_or_else(|| Failure::missing("transaction", self).within(what)).and_then(|text| Ok(id::parse(text)?))
        } else {
            Err(Failure::unequal("the outcome", "applied", self).within(what))
        }
    }

    /// The reply must be a 200 with this field holding an object: the object.
    pub(crate) fn object(&self, field: &str, what: &str) -> Result<&Value, Failure> {
        if self.status != 200 {
            return Err(Failure::unequal("the status", &200, self).within(what));
        }
        self.body.get(field).filter(|held| held.is_object()).ok_or_else(|| Failure::missing("object", self).within(field).within(what))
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
    pub(crate) fn create() -> Result<Self, Failure> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-carried-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(|why| Failure::file(&sealer_key, why))?;
        Ok(Self { sandbox, live, keys, sealer_key, environment, portal: secret() })
    }

    fn url_of(&self, environment: &Environment) -> &str {
        match environment {
            Environment::Sandbox => self.sandbox.url(),
            Environment::Live => self.live.url(),
        }
    }

    /// The ids of the units of the kind `kind` that `wall`, which the live database holds, states, read through a second engine as the
    /// writer holds them.
    pub(crate) fn units(&self, wall: Uuid, kind: &str) -> Result<Vec<Uuid>, Failure> {
        let url = self.url_of(&Environment::Live);
        support::project::run(async {
            let walls = self.reopened(url).await?;
            let opened = walls.reopen_all(&Clock::System).await?;
            let held = opened.iter().find(|each| each.wall() == wall).ok_or_else(|| Failure::missing("wall among the walls the database founded", &wall))?;
            let asked = Select::<Start<Marked>>::of()?.equals(StartColumn::Kind, Cell::Text(String::from(kind)));
            let starts: Vec<Start<Marked>> = walls.select(held.writer().map_err(Clone::clone)?, &asked).await?;
            let mut units: Vec<Uuid> = starts.iter().map(Start::unit).collect();
            units.sort();
            Ok(units)
        })
    }

    /// How many nodes of the kind Membership `wall`, which the live database holds, has begun (the founding's own nodes are of other kinds).
    pub(crate) fn nodes(&self, wall: Uuid) -> Result<usize, Failure> {
        let url = self.url_of(&Environment::Live);
        support::project::run(async {
            let walls = self.reopened(url).await?;
            let opened = walls.reopen_all(&Clock::System).await?;
            let held = opened.iter().find(|each| each.wall() == wall).ok_or_else(|| Failure::missing("wall among the walls the database founded", &wall))?;
            let headers: Vec<node::Header<Marked>> = walls.select(held.writer().map_err(Clone::clone)?, &Select::<node::Header<Marked>>::of()?).await?;
            Ok(headers.iter().filter(|header| header.under().name() == "Membership").count())
        })
    }

    /// The engine over the database at `url`, with the head store and the key service of these stores.
    async fn reopened(&self, url: &str) -> Result<Walls, Failure> {
        let sealer = support::project::sealer();
        let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(|why| Failure::variable("HEAD_STORE_BUCKET", why))?;
        let trust = Trust::from_env().map_err(|why| Failure::missing("trust of the head store", &why))?;
        let reader = S3Heads::connect(sealer.key(), bucket, 1, &trust).await?;
        let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(self.keys.url(), 2).await?);
        Ok(Walls::connect(url, 2, service, Anchor::new(Arc::new(reader), sealer.key())).await?)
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
fn exchange(address: &str, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, Failure> {
    let mut stream = TcpStream::connect(address)?;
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
    pub(crate) fn send(&self) -> Result<Reply, Failure> {
        exchange(&self.address, &self.method, &self.path, Some(&self.proof), self.body.as_ref())
    }
}

impl<'a> Server<'a> {
    pub(crate) fn start(stores: &'a Stores) -> Result<Self, Failure> {
        let portal_key = OriginKey::new(|_named| id::issue(), &stores.portal)?.public();
        let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_sreg-front"))
            .envs(stores.environment.clone())
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", stores.sandbox.url())
            .env("SREG_LIVE_URL", stores.live.url())
            .env("SREG_KEYS_URL", stores.keys.url())
            .env("SREG_PORTAL_KEY", base64(&portal_key.bytes()))
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let stdout = child.stdout.take().ok_or_else(|| Failure::missing("stdout", &child))?;
        let mut line = String::new();
        let _read = BufReader::new(stdout).read_line(&mut line)?;
        let address = line.trim().strip_prefix("listening ").ok_or_else(|| Failure::missing("address the front listens on", &line))?.to_owned();
        Ok(Self { child, address, stores })
    }

    /// The front stopped at once, as a crash stops it: no request it was serving is finished.
    pub(crate) fn kill(&mut self) -> Result<(), Failure> {
        self.child.kill()?;
        let _status = self.child.wait()?;
        Ok(())
    }

    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, `body` as JSON.
    pub(crate) fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, Failure> {
        exchange(&self.address, method, path, proof, body)
    }

    /// The platform wall's place and the portal's key as it signs there, read from the front now.
    fn portal(&self) -> Result<(Place, OriginKey), Failure> {
        let shown_platform = self.send("GET", "/v1/platform", None, None)?;
        let ids = |field: &str| -> Result<Uuid, Failure> { Ok(id::parse(&shown_platform.text(field, "the platform wall")?)?) };
        let (wall, origin, key, agent, action) = (ids("wall")?, ids("origin")?, ids("key")?, ids("agent")?, ids("action")?);
        let place = Place::new(wall, KeyIds::new(origin, key, agent), action);
        let signing = OriginKey::new(|named| place.key().named(named), &self.stores.portal)?;
        Ok((place, signing))
    }

    /// The platform wall the front shows.
    pub(crate) fn platform_wall(&self) -> Result<Uuid, Failure> {
        Ok(self.portal()?.0.wall())
    }

    /// A claim of the portal over `hash`, signed now.
    fn portal_proof(&self, hash: [u8; 32]) -> Result<Received, Failure> {
        let (place, signing) = self.portal()?;
        let made = id::issue();
        Ok(Claim::new(&signing, |name| place.named(made, &name), hash, Custom::Absent)?.sign(&signing)?)
    }

    /// A platform request signed by the portal and kept to send: its body as the proof's hash covers it.
    pub(crate) fn signed(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Signed, Failure> {
        let proof = support::project::Portal::of(&self.send("GET", "/v1/platform", None, None)?.body, &self.stores.portal)?.proof(method, path, body)?;
        Ok(Signed { address: self.address.clone(), method: method.to_owned(), path: path.to_owned(), proof, body: body.cloned() })
    }

    /// A platform request signed by the portal and sent.
    pub(crate) fn platform(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Reply, Failure> {
        self.signed(method, path, body)?.send()
    }

    /// The portal's word that a second factor was passed at `at` microseconds, for an act on `wall`.
    pub(crate) fn factor(&self, wall: Uuid, at: i64) -> Result<Value, Failure> {
        let received = self.portal_proof(Factor::hash(wall, at)?)?;
        Ok(json!({"at": at, "proof": ProofBody::shown(&received)}))
    }

    /// The chain of `wall`, which `environment`'s database holds, signed by the sealer this test is and written to the head store, as the
    /// separate sealer does (design.md E5).
    pub(crate) fn seal(&self, wall: Uuid, environment: &Environment) -> Result<usize, Failure> {
        let url = self.stores.url_of(environment);
        support::project::run(async {
            let sealer = support::project::sealer();
            let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(|why| Failure::variable("HEAD_STORE_BUCKET", why))?;
            let trust = Trust::from_env().map_err(|why| Failure::missing("trust of the head store", &why))?;
            let mut store = S3Heads::connect(sealer.key(), bucket, 1, &trust).await?;
            let walls = self.stores.reopened(url).await?;
            let reopened = walls.reopen_all(&Clock::System).await?;
            let opened = reopened.iter().find(|each| each.wall() == wall).ok_or_else(|| Failure::missing("wall among the walls the database founded", &wall))?;
            let chain = walls.stored_chain(opened.writer().map_err(Clone::clone)?).await?;
            match sealer.seal_log(chain, &mut store).await? {
                Outcome::Signed(written) => Ok(written),
                Outcome::Withheld(report) => Err(Failure::missing("signature of the chain", &report).within(&wall)),
            }
        })
    }

    /// A wall issued by the front in `environment`.
    pub(crate) fn issued(&self, environment: &Environment) -> Result<Uuid, Failure> {
        let issued = self.platform("POST", "/v1/walls", Some(&json!({"environment": environment})))?;
        Ok(id::parse(&issued.text("wall", "a wall issued")?)?)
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
    fn of(named: &Value) -> Result<Self, Failure> {
        let field = |name: &str| -> Result<Uuid, Failure> { named.get(name).and_then(Value::as_str).ok_or_else(|| Failure::missing("id", named).within(name)).and_then(|text| Ok(id::parse(text)?)) };
        Ok(Self { wall: field("wall")?, agent: field("agent")? })
    }
}

/// The proof of a place read: a claim of the secret's key on the secret's wall, which names the key's id as its agent, as the SDK does
/// before it knows the agent (the place route is what answers it).
fn place_proof(secret: &Secret) -> Result<Value, Failure> {
    let agent = secret.key();
    let place = Place::new(secret.wall(), KeyIds::new(secret.origin(), secret.key(), agent), id::issue());
    let key = secret.signing(agent)?;
    let made = id::issue();
    let hash = Asked::Place.hash(secret.key())?;
    let received = Claim::new(&key, |name| place.named(made, &name), hash, Custom::Absent)?.sign(&key)?;
    Ok(ProofBody::shown(&received))
}

/// The place read of the secret `secret`, signed by its own key: `GET /v1/keys/{key}/place`.
pub(crate) fn place_read(server: &Server<'_>, secret: &Secret) -> Result<Reply, Failure> {
    server.send("GET", &format!("/v1/keys/{}/place", secret.key()), Some(&place_proof(secret)?), None)
}

/// A developer's key: its secret and where it signs, as the front's place answer gave it.
pub(crate) struct Developer {
    secret: Secret,
    pub(crate) project: Where,
    pub(crate) environment: Option<Where>,
}

impl Developer {
    /// The key of the secret's text, its places asked of the front by a client that has never asked it before.
    pub(crate) fn of(server: &Server<'_>, text: &str) -> Result<Self, Failure> {
        let secret = Secret::parse(text)?;
        let placed = place_read(server, &secret)?;
        let project = Where::of(placed.object("project", "the key's place")?)?;
        let environment = placed.body.get("environment_wall").map(Where::of).transpose()?;
        Ok(Self { secret, project, environment })
    }

    /// Where the key signs on its environment's wall.
    pub(crate) fn wall(&self) -> Result<Where, Failure> {
        self.environment.clone().ok_or_else(|| Failure::missing("founded wall of the key's environment", &self.secret.key()))
    }

    /// The signer of one command at `at`.
    pub(crate) fn signer(&self, at: &Where) -> Result<Signer, Failure> {
        let place = Place::new(at.wall, KeyIds::new(self.secret.origin(), self.secret.key(), at.agent), id::issue());
        Ok(place.signer(self.secret.signing(at.agent)?, id::issue())?)
    }

    /// An act of `command` posted to the wall `at`, in the old form: the engine's stored bytes of the signed command.
    pub(crate) fn act(server: &Server<'_>, at: &Where, command: &Command) -> Result<Reply, Failure> {
        server.send("POST", &format!("/v1/walls/{}/acts", at.wall), None, Some(&json!({"command": base64(&Command::encode(command)?)})))
    }
}
