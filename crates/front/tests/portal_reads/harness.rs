//! What the portal's reads stand on: databases that outlive each front started on them, the front's binary, the portal's key signing its
//! platform requests and its reads of any wall, and a wall founded by its own first key as `jowgik found` founds it
//! (`contract::founding::Founder`). The restart tests' harness keeps the portal's secret to itself and the developer layer's starts one
//! front only, and both are existing test files, so this is its own file.

use base::id::{self, Uuid};
use engine::command::Command;
use contract::founding::Founder;
use contract::place::{KeyIds, Place};
use contract::state::{self, STATE};
use contract::wire::{Asked, Environment, ProofBody, base64};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use support::database::Database;
use trigger::claim::{Claim, Custom, Received, Signer};
use trigger::key::{KeyNamed, OriginKey};

/// A refusal or a failure as the text a test returns.
pub(crate) fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

/// A secret of 32 bytes from two issued ids.
fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// One HTTP reply: its status and its JSON.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Reply {
    status: u16,
    body: Value,
}

impl Reply {
    /// The reply must be a 200: the reply itself.
    pub(crate) fn given(self, what: &str) -> Result<Self, String> {
        if self.status == 200 { Ok(self) } else { Err(format!("{what}: want 200, got {self:?}")) }
    }

    /// The reply must be a 200 that holds this field as an id.
    pub(crate) fn id(&self, field: &str, what: &str) -> Result<Uuid, String> {
        match (self.status, self.body.get(field).and_then(Value::as_str)) {
            (200, Some(text)) => id::parse(text).map_err(shown),
            (_, _) => Err(format!("{what}: want 200 and an id {field}, got {self:?}")),
        }
    }

    /// The reply must be a 200 whose list `field` holds at least one entry.
    pub(crate) fn lists(&self, field: &str, what: &str) -> Result<(), String> {
        match (self.status, self.body.get(field).and_then(Value::as_array)) {
            (200, Some(listed)) if !listed.is_empty() => Ok(()),
            (_, _) => Err(format!("{what}: want 200 and a non-empty list {field}, got {self:?}")),
        }
    }

    /// The reply must be a refusal of this status and code.
    pub(crate) fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), String> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) { Ok(()) } else { Err(format!("{what}: want {status} {code}, got {self:?}")) }
    }
}

impl Reply {
    /// The reply must be a 200: its body.
    pub(crate) fn body(&self, what: &str) -> Result<&Value, String> {
        if self.status == 200 { Ok(&self.body) } else { Err(format!("{what}: want 200, got {self:?}")) }
    }

}

impl Server<'_> {
    /// A platform read of `target`, its query with it, signed by the portal.
    pub(crate) fn ordered(&self, target: &str) -> Result<Reply, String> {
        let proof = support::project::Portal::of(&self.send("GET", "/v1/platform", None, None)?.body, &self.stores.portal)?.proof("GET", target, None)?;
        self.send("GET", target, Some(&proof), None)
    }
}

impl Signing {
    /// The read `asked` of this key's wall at `route`, its query with it, the claim signing the method and the whole target.
    pub(crate) fn request(&self, server: &Server<'_>, route: &str, asked: Asked) -> Result<Reply, String> {
        let wall = self.place.wall();
        let target = format!("/v1/walls/{wall}/{route}");
        let proof = ProofBody::shown(&self.proof(asked.request(wall, "GET", &target, &[]).map_err(shown)?)?);
        server.send("GET", &target, Some(&proof), None)
    }
}

/// The databases, the head store's file and the portal's secret, all of which outlive each front that runs on them.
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
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-portal-reads-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(shown)?;
        Ok(Self { sandbox, live, keys, sealer_key, environment, portal: secret() })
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

    /// The portal as it signs, under the ids the front shows now.
    pub(crate) fn portal(&self) -> Result<Signing, String> {
        let platform = self.send("GET", "/v1/platform", None, None)?;
        let ids = |field: &str| platform.id(field, "the platform wall");
        Ok(Signing { place: Place::new(ids("wall")?, KeyIds::new(ids("origin")?, ids("key")?, ids("agent")?), ids("action")?), secret: self.stores.portal.clone() })
    }

    /// A platform request signed by the portal: its body as the proof's hash covers it.
    pub(crate) fn platform(&self, method: &str, path: &str, body: &Value) -> Result<Reply, String> {
        let proof = support::project::Portal::of(&self.send("GET", "/v1/platform", None, None)?.body, &self.stores.portal)?.proof(method, path, Some(body))?;
        self.send(method, path, Some(&proof), Some(body))
    }
}

/// A key as it signs on one wall.
pub(crate) struct Signing {
    place: Place,
    secret: Vec<u8>,
}

impl Signing {
    /// The same key signing on `wall`.
    pub(crate) fn on(&self, wall: Uuid) -> Self {
        Self { place: Place::new(wall, self.place.key(), self.place.action()), secret: self.secret.clone() }
    }

    /// Another secret under the same ids: a forger's.
    pub(crate) fn forged(&self) -> Self {
        Self { place: self.place.clone(), secret: secret() }
    }

    /// The agent the key's claims name.
    pub(crate) fn agent(&self) -> Uuid {
        self.place.key().named(KeyNamed::Agent)
    }

    fn key(&self) -> Result<OriginKey, String> {
        let ids = self.place.key();
        OriginKey::new(|named| ids.named(named), &self.secret).map_err(shown)
    }

    /// The signer of one command.
    pub(crate) fn signer(&self) -> Result<Signer, String> {
        self.place.signer(self.key()?, id::issue()).map_err(shown)
    }

    /// A claim over `hash`, signed now.
    fn proof(&self, hash: [u8; 32]) -> Result<Received, String> {
        let key = self.key()?;
        let made = id::issue();
        Claim::new(&key, |name| self.place.named(made, name), hash, Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)
    }

    /// The facts `unit` holds now, read on this key's wall.
    pub(crate) fn facts(&self, server: &Server<'_>, unit: Uuid) -> Result<Reply, String> {
        let proof = ProofBody::shown(&self.proof(Asked::Facts.hash(unit).map_err(shown)?)?);
        server.send("POST", &format!("/v1/walls/{}/reads", self.place.wall()), None, Some(&json!({"unit": unit.to_string(), "proof": proof})))
    }

    /// The units of `kind`, listed on this key's wall.
    pub(crate) fn units(&self, server: &Server<'_>, kind: &str) -> Result<Reply, String> {
        let wall = self.place.wall();
        let proof = ProofBody::shown(&self.proof(Asked::Units.named(wall, kind).map_err(shown)?)?);
        server.send("GET", &format!("/v1/walls/{wall}/units?kind={kind}"), Some(&proof), None)
    }

    /// The kinds of this key's wall.
    pub(crate) fn kinds(&self, server: &Server<'_>) -> Result<Reply, String> {
        let wall = self.place.wall();
        let proof = ProofBody::shown(&self.proof(Asked::Kinds.hash(wall).map_err(shown)?)?);
        server.send("GET", &format!("/v1/walls/{wall}/kinds"), Some(&proof), None)
    }

    /// `command` posted to this key's wall as the engine's stored bytes.
    pub(crate) fn act(&self, server: &Server<'_>, command: &Command) -> Result<Reply, String> {
        server.send("POST", &format!("/v1/walls/{}/acts", self.place.wall()), None, Some(&json!({"command": base64(&Command::encode(command).map_err(shown)?)})))
    }
}

/// A wall issued in `environment` and its founding by a first key made here, as the wire carries it, not yet sent.
pub(crate) struct Founding {
    pub(crate) wall: Uuid,
    pub(crate) first: Signing,
    pub(crate) body: Value,
}

impl Founding {
    pub(crate) fn issued(server: &Server<'_>, environment: Environment) -> Result<Self, String> {
        let wall = server.platform("POST", "/v1/walls", &json!({"environment": environment}))?.id("wall", "a wall issued")?;
        let founder = Founder::of(wall).map_err(shown)?;
        let first = Signing { place: Place::new(wall, KeyIds::new(id::issue(), id::issue(), founder.agent()), id::issue()), secret: secret() };
        let command = founder.command(first.signer()?, "founds the wall", &[state::declared(STATE).map_err(shown)?]).map_err(shown)?;
        let ids = first.place.key();
        let body = json!({
            "wall": wall.to_string(),
            "command": base64(&Command::encode(&command).map_err(shown)?),
            "key": {
                "origin": ids.named(KeyNamed::Origin).to_string(),
                "id": ids.named(KeyNamed::Id).to_string(),
                "agent": ids.named(KeyNamed::Agent).to_string(),
                "public": base64(&first.key()?.public().bytes()),
            },
        });
        Ok(Self { wall, first, body })
    }
}
