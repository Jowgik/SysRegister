//! Who ordered and why, as the engine records an order of the platform's administration (design.md section 8: "a superuser may do on a
//! product wall what its developer does, and every such act, order and close is recorded under the admin's own id with its reason"; ADR
//! 0017, points 1 and 3): the stop, the restore, the delete and the definitions rollback each write an act whose reason names the
//! administrator and holds the reason they gave, read back from the wall's own transactions through a second engine. A body that names no
//! administrator is an older console's: its act says that none was named. Over real HTTP against the front's binary. Tests use no assert
//! macro (clippy.toml): each returns `Result<(), Failure>`.

use base::id::{self, Uuid};
use base::mark::Read as Marked;
use contract::definitions::{Compiled, Definitions};
use contract::names::Names;
use contract::place::{KeyIds, Place};
use contract::wire::{Asked, ProofBody, base64};
use engine::cause::Cause;
use engine::command::Command;
use engine::keys::{KeyService, KeyStore};
use engine::read::Read as Select;
use engine::walls::{Anchor, Walls};
use engine::writer::Clock;
use sealer::s3::{S3Heads, Trust};
use sealer::signing::Outcome;
use serde_json::{Value, json};
use serve::deploy::{Deploy, DeployAnswer, Target};
use serve::keys::Secret;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use std::sync::Arc;
use support::database::Database;
use support::failure::Failure;
use support::project::{Portal, key_order, run, sealer};
use transaction::Header;
use trigger::claim::{Claim, Custom, Received};
use trigger::key::OriginKey;

/// The abstract unit's code of an id that is not of version 7 (`IdNotVersion7`).
const ID_NOT_VERSION_7: &str = "JG201";
/// The transaction unit's code of a reason with nothing a reader can see (`ReasonBlank`).
const REASON_BLANK: &str = "JG500";
/// The front's code of a restore of a product that is not stopped (`Refusal::ProductNotStopped`).
const NOT_STOPPED: &str = "JG1624";

/// The route of the products.
const PRODUCTS: &str = "/v1/platform/products";

/// Why the administrator orders, as they typed it.
const REASON: &str = "ticket 4821: the owner asked support for it";

/// A secret of 32 bytes from two issued ids.
fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// The front's binary, built once by the workspace's own cargo in the profile this test was built in.
fn front_binary() -> Result<std::path::PathBuf, Failure> {
    static BUILT: std::sync::OnceLock<Result<std::path::PathBuf, Failure>> = std::sync::OnceLock::new();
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

/// One HTTP reply: its status and its JSON.
#[derive(Debug)]
struct Reply {
    status: u16,
    body: Value,
}

impl Reply {
    /// The reply must be a 200.
    fn ok(self, what: &str) -> Result<Self, Failure> {
        if self.status == 200 { Ok(self) } else { Err(Failure::unequal("the status", &200, &self).within(what)) }
    }

    /// The reply must have this status and this code.
    fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), Failure> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) { Ok(()) } else { Err(Failure::unequal("the refusal", &(status, code), self).within(what)) }
    }

    /// The text at `path` in the reply.
    fn text(&self, path: &str) -> Result<&str, Failure> {
        self.body.pointer(path).and_then(Value::as_str).ok_or_else(|| Failure::missing("text at this path", self).within(path))
    }

    /// The id at `path` in the reply.
    fn id(&self, path: &str) -> Result<Uuid, Failure> {
        Ok(id::parse(self.text(path)?)?)
    }
}

/// The front's binary on databases of its own, with a head store the test is the sealer of; killed, then its databases dropped, when the
/// test ends.
struct Server {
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
    fn start() -> Result<Self, Failure> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-admin-named-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, sealer().key().to_bytes()).map_err(|why| Failure::file(&sealer_key, why))?;
        let mut child = std::process::Command::new(front_binary()?)
            .envs(environment)
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", sandbox.url())
            .env("SREG_LIVE_URL", live.url())
            .env("SREG_KEYS_URL", keys.url())
            .env("SREG_PORTAL_KEY", base64(&portal_key.bytes()))
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let stdout = child.stdout.take().ok_or_else(|| Failure::missing("stdout", &child))?;
        let mut printed = String::new();
        let _read = BufReader::new(stdout).read_line(&mut printed)?;
        let address = printed.trim().strip_prefix("listening ").ok_or_else(|| Failure::missing("address the front listens on", &printed))?.to_owned();
        Ok(Self { child, address, sealer_key, portal, sandbox, live, keys })
    }

    /// One request over its own connection: `proof` goes in the `jowgik-proof` header, `body` as JSON.
    fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>) -> Result<Reply, Failure> {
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

    /// The platform wall as the front names it to the portal.
    fn shown_platform(&self) -> Result<Reply, Failure> {
        self.send("GET", "/v1/platform", None, None)?.ok("the platform wall")
    }

    /// A platform request signed by the portal: its body as the proof's hash covers it.
    fn platform(&self, path: &str, body: &Value) -> Result<Reply, Failure> {
        let proof = Portal::of(&self.shown_platform()?.body, &self.portal)?.proof("POST", path, Some(body))?;
        self.send("POST", path, Some(&proof), Some(body))
    }

    /// The administration's order `order` on `product`, its body `body`.
    fn ordered(&self, product: Uuid, order: &str, body: &Value) -> Result<Reply, Failure> {
        self.platform(&format!("{PRODUCTS}/{product}/admin/{order}"), body)
    }

    /// A second engine on the database at `url`, which reads what the front wrote.
    async fn engine(&self, url: &str) -> Result<Walls, Failure> {
        let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(|why| Failure::variable("HEAD_STORE_BUCKET", why))?;
        let trust = Trust::from_env().map_err(|why| Failure::missing("trust of the head store", &why))?;
        let reader = S3Heads::connect(sealer().key(), bucket, 1, &trust).await?;
        let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(self.keys.url(), 2).await?);
        Ok(Walls::connect(url, 2, service, Anchor::new(Arc::new(reader), sealer().key())).await?)
    }

    /// The chain of the project wall `wall` signed by the sealer this test is and written to the head store (design.md E5).
    fn seal(&self, wall: Uuid) -> Result<usize, Failure> {
        run(async {
            let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(|why| Failure::variable("HEAD_STORE_BUCKET", why))?;
            let trust = Trust::from_env().map_err(|why| Failure::missing("trust of the head store", &why))?;
            let mut store = S3Heads::connect(sealer().key(), bucket, 1, &trust).await?;
            let walls = self.engine(self.live.url()).await?;
            let reopened = walls.reopen_all(&Clock::System).await?;
            let opened = reopened.iter().find(|each| each.wall() == wall).ok_or_else(|| Failure::missing("wall among the walls the database founded", &wall))?;
            let chain = walls.stored_chain(opened.writer().map_err(Clone::clone)?).await?;
            match sealer().seal_log(chain, &mut store).await? {
                Outcome::Signed(written) => Ok(written),
                Outcome::Withheld(report) => Err(Failure::missing("signature of the chain", &report).within(&wall)),
            }
        })
    }

    /// The reason of every transaction of `wall`, which the database at `url` holds.
    fn reasons(&self, wall: Uuid, url: &str) -> Result<Vec<String>, Failure> {
        run(async {
            let walls = self.engine(url).await?;
            let reopened = walls.reopen_all(&Clock::System).await?;
            let opened = reopened.iter().find(|each| each.wall() == wall).ok_or_else(|| Failure::missing("wall among the walls the database founded", &wall))?;
            let writer = opened.writer().map_err(Clone::clone)?;
            let headers: Vec<Header<Cause, Marked>> = walls.select(writer, &Select::<Header<Cause, Marked>>::of()?).await?;
            Ok(headers.iter().map(|header| String::from(header.reason())).collect())
        })
    }

    /// `wall`, which the database at `url` holds, must have exactly one act for the reason `wanted`.
    fn recorded_once(&self, wall: Uuid, url: &str, wanted: &str) -> Result<(), Failure> {
        let reasons = self.reasons(wall, url)?;
        if reasons.iter().filter(|reason| reason.as_str() == wanted).count() == 1 { Ok(()) } else { Err(Failure::unequal("the reasons of the wall's acts, one of them", wanted, &reasons)) }
    }
}

/// The words an act on the order of the administrator `admin` names them with, `portal` being the agent that signed the order.
fn named(admin: Uuid, portal: Uuid) -> String {
    format!("the platform's administration, the administrator {admin}, signed by the agent {portal}, for: {REASON}")
}

/// A developer started with their organization: the developer, then the organization.
fn started(server: &Server) -> Result<(Uuid, Uuid), Failure> {
    let (developer, organization) = (id::issue(), id::issue());
    let body = json!({"account": "owner@example.test", "organization": "Mail Inc", "carried": {"developer": developer.to_string(), "organization": organization.to_string()}});
    let _started = server.platform("/v1/platform/developer", &body)?.ok("the owner started")?;
    Ok((developer, organization))
}

/// A product recorded without a wall, so its orders end and make no key.
fn recorded(server: &Server) -> Result<Uuid, Failure> {
    let (developer, organization) = started(server)?;
    server.platform(PRODUCTS, &json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "Mailer"}))?.ok("the product recorded")?.id("/product")
}

/// The stop, the restore and the delete an administrator orders each stand in the platform wall's record under the administrator's own id
/// and the reason they typed; the delete's two acts, to closing and to closed, both.
#[test]
fn audited_an_administrators_stop_restore_and_delete_name_them_and_their_reason() -> Result<(), Failure> {
    let server = Server::start()?;
    let product = recorded(&server)?;
    let admin = id::issue();
    for order in ["stop", "restore", "delete"] {
        let _done = server.ordered(product, order, &json!({"admin": admin.to_string(), "reason": REASON}))?.ok(order)?;
    }
    let platform = server.shown_platform()?;
    let (wall, words) = (platform.id("/wall")?, named(admin, platform.id("/agent")?));
    for act in [
        format!("stops the product on the order of {words}"),
        format!("restores the product on the order of {words}"),
        format!("closes the product on the order of {words}"),
        format!("the product is closed, every key of its walls ended, on the order of {words}"),
    ] {
        server.recorded_once(wall, server.live.url(), &act)?;
    }
    Ok(())
}

/// A body with no administrator, as an admin console older than the field sends it, is served, and its act says that none was named.
#[test]
fn compatible_an_older_consoles_order_is_served_and_recorded_as_naming_no_administrator() -> Result<(), Failure> {
    let server = Server::start()?;
    let product = recorded(&server)?;
    let _stopped = server.ordered(product, "stop", &json!({"reason": REASON}))?.ok("an older console's stop")?;
    let platform = server.shown_platform()?;
    let act = format!("stops the product on the order of the platform's administration, which named no administrator, signed by the agent {}, for: {REASON}", platform.id("/agent")?);
    server.recorded_once(platform.id("/wall")?, server.live.url(), &act)
}

/// An administrator's id the ledger would not hold, one of version 4, and a reason with nothing to read are refused before any act: the
/// product is still active, so its restore is refused.
#[test]
fn enforced_an_order_with_no_readable_id_or_reason_is_refused_before_any_act() -> Result<(), Failure> {
    let server = Server::start()?;
    let product = recorded(&server)?;
    let admin = id::issue().to_string();
    server.ordered(product, "stop", &json!({"admin": "7d444840-9dc0-41d1-b245-5ffdce74fad2", "reason": REASON}))?.refused(400, ID_NOT_VERSION_7, "an administrator named by a version 4 id")?;
    server.ordered(product, "stop", &json!({"admin": admin, "reason": "  "}))?.refused(400, REASON_BLANK, "a blank reason")?;
    server.ordered(product, "restore", &json!({"admin": admin, "reason": REASON}))?.refused(409, NOT_STOPPED, "a restore after the refused stops")
}

/// The developer's Sandbox key of a product whose walls the front founded, and the agent it signs as on each.
struct Keyed {
    secret: Secret,
    project: (Uuid, Uuid),
    sandbox: (Uuid, Uuid),
}

impl Keyed {
    /// A product with a project wall and its developer's sandbox wall, both founded by the front: the product and its Sandbox key.
    fn product(server: &Server) -> Result<(Uuid, Self), Failure> {
        let (developer, organization) = started(server)?;
        let issued = |environment: &str| -> Result<Uuid, Failure> { server.platform("/v1/walls", &json!({"environment": environment}))?.ok("a wall issued")?.id("/wall") };
        let project = issued("live")?;
        let body = json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "Notes", "project": {"wall": project.to_string()}});
        let made = server.platform(PRODUCTS, &body)?.ok("the product made")?;
        let product = made.id("/product")?;
        let _signed = server.seal(project)?;
        let joining = json!({"developer": developer.to_string(), "sandbox": {"wall": issued("sandbox")?.to_string()}});
        let _joined = server.platform(&format!("{PRODUCTS}/{product}/members"), &joining)?.ok("the sandbox wall founded")?;
        let key = server.platform(&format!("{PRODUCTS}/{product}/keys"), &key_order(&developer, "sandbox", "deploy"))?.ok("the key ordered")?;
        let secret = Secret::parse(key.text("/secret")?)?;
        let proof = ProofBody::shown(&claimed(&secret, secret.wall(), secret.key(), Asked::Place.hash(secret.key())?)?);
        let placed = server.send("GET", &format!("/v1/keys/{}/place", secret.key()), Some(&proof), None)?.ok("the key's place")?;
        let at = |named: &str| -> Result<(Uuid, Uuid), Failure> { Ok((placed.id(&format!("/{named}/wall"))?, placed.id(&format!("/{named}/agent"))?)) };
        let (project, sandbox) = (at("project")?, at("environment_wall")?);
        Ok((product, Self { secret, project, sandbox }))
    }

    /// The deploy of `definitions` to the sandbox wall, run until nothing is left to sign, the sealer signing the project's chain after
    /// each call.
    fn deploy(&self, server: &Server, definitions: &str) -> Result<(), Failure> {
        let compiled: Compiled = Definitions::parse(definitions)?.compile(&Names::of(self.project.0), definitions)?;
        let proof = |(wall, agent): (Uuid, Uuid)| -> Result<Received, Failure> { claimed(&self.secret, wall, agent, Deploy::asked(wall, &Target::Sandbox)?) };
        let mut acts: Vec<(Uuid, Command)> = Vec::new();
        for _round in 0_u8..8_u8 {
            let body = Deploy::request(definitions, &Target::Sandbox, self.sandbox.0, &proof(self.project)?, &proof(self.sandbox)?, &acts)?;
            let reply = server.send("POST", &format!("/v1/walls/{}/deploy", self.project.0), None, Some(&body))?.ok("a deploy call")?;
            let answer: DeployAnswer = serde_json::from_value(reply.body.clone()).map_err(|why| Failure::from(why).within(&reply))?;
            let _signed = server.seal(self.project.0)?;
            if answer.done() {
                return Ok(());
            }
            acts = answer.signed(&compiled, |wall| {
                let agent = if wall == self.project.0 { self.project.1 } else { self.sandbox.1 };
                let place = Place::new(wall, KeyIds::new(self.secret.origin(), self.secret.key(), agent), id::issue());
                place.signer(self.secret.signing(agent)?, id::issue())
            })?;
        }
        Err(Failure::missing("end of the deploy within 8 calls", &compiled))
    }
}

/// The claim of the key `secret` as `agent` on `wall` over `hash`, signed now.
fn claimed(secret: &Secret, wall: Uuid, agent: Uuid, hash: [u8; 32]) -> Result<Received, Failure> {
    let (key, place, claim) = (secret.signing(agent)?, Place::new(wall, KeyIds::new(secret.origin(), secret.key(), agent), id::issue()), id::issue());
    Ok(Claim::new(&key, |named| place.named(claim, &named), hash, Custom::Absent)?.sign(&key)?)
}

/// A definitions file of one kind, a note of three states that takes the steps `steps`.
fn notes(steps: &Value) -> String {
    let text = |only: &Value| json!({"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": only});
    json!({"kinds": [{
        "name": "Note",
        "atom": "entity",
        "access": "open",
        "state": "status",
        "first": "draft",
        "steps": steps,
        "facts": [
            {"name": "status", "sensitive": false, "required": true, "limits": text(&json!({"only": ["draft", "published", "archived"]}))},
            {"name": "title", "sensitive": false, "required": true, "limits": text(&json!("any"))},
        ],
    }]})
    .to_string()
}

/// The rollback an administrator orders moves the sandbox wall back by an act of the product's keeper on that wall, whose reason names
/// the administrator and holds the reason they typed.
#[test]
fn audited_an_administrators_rollback_names_them_and_their_reason_on_the_wall_it_moves() -> Result<(), Failure> {
    let server = Server::start()?;
    let (product, keyed) = Keyed::product(&server)?;
    let (publish, archive) = (json!({"from": "draft", "to": "published"}), json!({"from": "published", "to": "archived"}));
    keyed.deploy(&server, &notes(&json!([publish])))?;
    keyed.deploy(&server, &notes(&json!([publish, archive])))?;
    let admin = id::issue();
    let rolled = server.ordered(product, "rollback", &json!({"admin": admin.to_string(), "reason": REASON}))?.ok("the administrator's rollback")?;
    if rolled.body.get("moved").and_then(Value::as_i64) != Some(1) {
        return Err(Failure::unequal("the count of kind moves", &1, &rolled));
    }
    let words = named(admin, server.shown_platform()?.id("/agent")?);
    server.recorded_once(keyed.sandbox.0, server.sandbox.url(), &format!("rolls the wall back to the last stable kind version, on the order of {words}"))
}

/// A rollback's act on the sandbox wall, applied or refused by the engine, is recorded with a reason that names the administrator and
/// holds the reason they typed.
#[test]
fn audited_an_administrators_rollback_is_recorded_under_their_id_whatever_its_outcome() -> Result<(), Failure> {
    let server = Server::start()?;
    let (product, keyed) = Keyed::product(&server)?;
    let (publish, archive) = (json!({"from": "draft", "to": "published"}), json!({"from": "published", "to": "archived"}));
    keyed.deploy(&server, &notes(&json!([publish])))?;
    keyed.deploy(&server, &notes(&json!([publish, archive])))?;
    let admin = id::issue();
    let _outcome = server.ordered(product, "rollback", &json!({"admin": admin.to_string(), "reason": REASON}))?;
    let words = named(admin, server.shown_platform()?.id("/agent")?);
    server.recorded_once(keyed.sandbox.0, server.sandbox.url(), &format!("rolls the wall back to the last stable kind version, on the order of {words}"))
}
