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
use support::failure::Failure;
use trigger::claim::{Claim, Custom, Received, Signer};
use trigger::key::{KeyNamed, OriginKey};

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
    pub(crate) fn given(self, what: &str) -> Result<Self, Failure> {
        if self.status == 200 { Ok(self) } else { Err(Failure::unequal("the status", &200, &self).within(what)) }
    }

    /// The reply must be a 200 that holds this field as an id.
    pub(crate) fn id(&self, field: &str, what: &str) -> Result<Uuid, Failure> {
        match (self.status, self.body.get(field).and_then(Value::as_str)) {
            (200, Some(text)) => Ok(id::parse(text)?),
            (_, _) => Err(Failure::unequal("the status and the id", &(200, field), self).within(what)),
        }
    }

    /// The reply must be a 200 whose list `field` holds at least one entry.
    pub(crate) fn lists(&self, field: &str, what: &str) -> Result<(), Failure> {
        match (self.status, self.body.get(field).and_then(Value::as_array)) {
            (200, Some(listed)) if !listed.is_empty() => Ok(()),
            (_, _) => Err(Failure::unequal("the status and the list that holds an entry", &(200, field), self).within(what)),
        }
    }

    /// The reply must be a refusal of this status and code.
    pub(crate) fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), Failure> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) { Ok(()) } else { Err(Failure::unequal("the refusal", &(status, code), self).within(what)) }
    }
}

impl Reply {
    /// The reply must be a 200: its body.
    pub(crate) fn body(&self, what: &str) -> Result<&Value, Failure> {
        if self.status == 200 { Ok(&self.body) } else { Err(Failure::unequal("the status", &200, self).within(what)) }
    }

}

impl Server<'_> {
    /// A platform read of `target`, its query with it, signed by the portal.
    pub(crate) fn ordered(&self, target: &str) -> Result<Reply, Failure> {
        let proof = support::project::Portal::of(&self.send("GET", "/v1/platform", None, None)?.body, &self.stores.portal)?.proof("GET", target, None)?;
        self.send("GET", target, Some(&proof), None)
    }
}

impl Signing {
    /// The read `asked` of this key's wall at `route`, its query with it, the claim signing the method and the whole target.
    pub(crate) fn request(&self, server: &Server<'_>, route: &str, asked: Asked) -> Result<Reply, Failure> {
        let wall = self.place.wall();
        let target = format!("/v1/walls/{wall}/{route}");
        let proof = ProofBody::shown(&self.proof(asked.request(wall, "GET", &target, &[])?)?);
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
    pub(crate) fn create() -> Result<Self, Failure> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-portal-reads-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(|why| Failure::file(&sealer_key, why))?;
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

    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, `body` as JSON.
    pub(crate) fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, Failure> {
        let mut stream = TcpStream::connect(&self.address)?;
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

    /// The portal as it signs, under the ids the front shows now.
    pub(crate) fn portal(&self) -> Result<Signing, Failure> {
        let platform = self.send("GET", "/v1/platform", None, None)?;
        let ids = |field: &str| platform.id(field, "the platform wall");
        let wall = ids("wall")?;
        Ok(Signing { place: Place::new(wall, KeyIds::new(ids("origin")?, ids("key")?, ids("agent")?), ids("action")?), reading: wall, secret: self.stores.portal.clone() })
    }

    /// A platform request signed by the portal: its body as the proof's hash covers it.
    pub(crate) fn platform(&self, method: &str, path: &str, body: &Value) -> Result<Reply, Failure> {
        let proof = support::project::Portal::of(&self.send("GET", "/v1/platform", None, None)?.body, &self.stores.portal)?.proof(method, path, Some(body))?;
        self.send(method, path, Some(&proof), Some(body))
    }
}

/// A key as it signs on one wall.
pub(crate) struct Signing {
    place: Place,
    reading: Uuid,
    secret: Vec<u8>,
}

impl Signing {
    /// The same key reading `wall`: the portal's console signs its read claim on the platform wall, where its key stands.
    pub(crate) fn on(&self, wall: Uuid) -> Self {
        Self { place: self.place.clone(), reading: wall, secret: self.secret.clone() }
    }

    /// Another secret under the same ids: a forger's.
    pub(crate) fn forged(&self) -> Self {
        Self { place: self.place.clone(), reading: self.reading, secret: secret() }
    }

    /// The agent the key's claims name.
    pub(crate) fn agent(&self) -> Uuid {
        self.place.key().named(&KeyNamed::Agent)
    }

    fn key(&self) -> Result<OriginKey, Failure> {
        let ids = self.place.key();
        Ok(OriginKey::new(|named| ids.named(named), &self.secret)?)
    }

    /// The signer of one command.
    pub(crate) fn signer(&self) -> Result<Signer, Failure> {
        Ok(self.place.signer(self.key()?, id::issue())?)
    }

    /// A claim over `hash`, signed now.
    fn proof(&self, hash: [u8; 32]) -> Result<Received, Failure> {
        let key = self.key()?;
        let made = id::issue();
        Ok(Claim::new(&key, |name| self.place.named(made, &name), hash, Custom::Absent)?.sign(&key)?)
    }

    /// The facts `unit` holds now, read on the wall this signer reads.
    pub(crate) fn facts(&self, server: &Server<'_>, unit: Uuid) -> Result<Reply, Failure> {
        let proof = ProofBody::shown(&self.proof(Asked::Facts.hash(unit)?)?);
        server.send("POST", &format!("/v1/walls/{}/reads", self.reading), None, Some(&json!({"unit": unit.to_string(), "proof": proof})))
    }

    /// The units of `kind`, listed on the wall this signer reads.
    pub(crate) fn units(&self, server: &Server<'_>, kind: &str) -> Result<Reply, Failure> {
        let wall = self.reading;
        let proof = ProofBody::shown(&self.proof(Asked::Units.named(wall, kind)?)?);
        server.send("GET", &format!("/v1/walls/{wall}/units?kind={kind}"), Some(&proof), None)
    }

    /// The kinds of the wall this signer reads.
    pub(crate) fn kinds(&self, server: &Server<'_>) -> Result<Reply, Failure> {
        let wall = self.reading;
        let proof = ProofBody::shown(&self.proof(Asked::Kinds.hash(wall)?)?);
        server.send("GET", &format!("/v1/walls/{wall}/kinds"), Some(&proof), None)
    }

    /// `command` posted to the wall this signer reads as the engine's stored bytes.
    pub(crate) fn act(&self, server: &Server<'_>, command: &Command) -> Result<Reply, Failure> {
        server.send("POST", &format!("/v1/walls/{}/acts", self.reading), None, Some(&json!({"command": base64(&Command::encode(command)?)})))
    }
}

/// A wall issued in `environment` and its founding by a first key made here, as the wire carries it, not yet sent.
pub(crate) struct Founding {
    pub(crate) wall: Uuid,
    pub(crate) first: Signing,
    pub(crate) body: Value,
}

impl Founding {
    pub(crate) fn issued(server: &Server<'_>, environment: &Environment) -> Result<Self, Failure> {
        let wall = server.platform("POST", "/v1/walls", &json!({"environment": environment}))?.id("wall", "a wall issued")?;
        let founder = Founder::of(wall)?;
        let first = Signing { place: Place::new(wall, KeyIds::new(id::issue(), id::issue(), founder.agent()), id::issue()), reading: wall, secret: secret() };
        let command = founder.command(first.signer()?, "founds the wall", &[state::declared(STATE)?])?;
        let ids = first.place.key();
        let body = json!({
            "wall": wall.to_string(),
            "command": base64(&Command::encode(&command)?),
            "key": {
                "origin": ids.named(&KeyNamed::Origin).to_string(),
                "id": ids.named(&KeyNamed::Id).to_string(),
                "agent": ids.named(&KeyNamed::Agent).to_string(),
                "public": base64(&first.key()?.public().bytes()),
            },
        });
        Ok(Self { wall, first, body })
    }
}
