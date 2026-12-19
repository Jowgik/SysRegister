//! A write to a product's wall after its closing (ADR 0011: "A write racing the closing act is judged before or after it, never mixed; a
//! write after closing is refused"), over real HTTP. Two products of one organization, each with a project wall founded by the developer's
//! own key, so the key stands after the closing and its write reaches the front's admission rather than the key's end (JG409). One
//! product's closing is recorded on the platform wall by the operator's act while the front is stopped, as a delete that stopped after it
//! leaves it; the front started after reads its standings from that record. Tests use no assert macro (clippy.toml): each returns
//! `Result<(), String>`.

use base::fact::FactType;
use base::id::{self, Uuid};
use base::mark::Read as Marked;
use contract::founding::Founder;
use contract::place::{KeyIds, Place};
use contract::state::{STATE, State};
use contract::wire::base64;
use engine::command::{Changing, Command, Starting};
use engine::keys::{KeyService, KeyStore, ValueId};
use engine::outcome::Outcome;
use engine::read::Read as Asked;
use engine::walls::{Anchor, Walls};
use engine::writer::Clock;
use record::fact::FactRow;
use sealer::s3::{S3Heads, Trust};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use std::sync::Arc;
use store::record::fact::FactColumn;
use store::stored::Cell;
use store::trigger::key::KeyColumn;
use support::database::Database;
use trigger::claim::Signer;
use trigger::key::{KeyRow, OriginKey};

/// The front's code of a product closing or closed.
const NOT_ACTIVE: &str = "JG1577";

/// The route of the products.
const PRODUCTS: &str = "/v1/platform/products";

/// A refusal or a failure as the text a test returns.
fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

/// A secret of 32 bytes from two issued ids.
fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// The databases, the head store's settings and the portal's secret a front runs on, all of which outlive each front that runs on them.
struct Stores {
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
    fn create() -> Result<Self, String> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-closed-writes-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(shown)?;
        Ok(Self { sandbox, live, keys, sealer_key, environment, portal: secret() })
    }

    /// The product `product` moved to closing by the operator's act on the platform wall `platform`, applied by the platform wall's own
    /// writer while no front runs, signed by the operator's key, whose seed the key service opens from the sealed fact the wall keeps:
    /// the act the front's delete makes first, and the record a delete that stopped after it leaves.
    fn closing_recorded(&self, platform: Uuid, product: Uuid) -> Result<(), String> {
        support::project::run(async {
            let sealer = support::project::sealer();
            let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(shown)?;
            let trust = Trust::from_env().map_err(shown)?;
            let reader = S3Heads::connect(sealer.key(), bucket, 1, &trust).await.map_err(shown)?;
            let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(self.keys.url(), 2).await.map_err(shown)?);
            let live = Walls::connect(self.live.url(), 2, Arc::clone(&service), Anchor::new(Arc::new(reader), sealer.key())).await.map_err(shown)?;
            let reopened = live.reopen_all(&Clock::System).await.map_err(shown)?;
            let opened = reopened.iter().find(|each| each.wall() == platform).ok_or_else(|| format!("the platform wall {platform} is not among the live walls"))?;
            let writer = opened.writer().map_err(shown)?;
            let by_secret = Asked::<FactRow<Marked>>::of().map_err(shown)?.equals(FactColumn::Attribute, Cell::Id(serve::platform::OPERATOR_SECRET));
            let sealed: Vec<FactRow<Marked>> = live.select(writer, &by_secret).await.map_err(shown)?;
            let [sealed] = sealed.as_slice() else { return Err(format!("want one sealed operator's secret, got {}", sealed.len())) };
            let blob = sealed.value().bytes_or(String::from("the sealed secret is no bytes"))?.to_vec();
            let plain = service.open_value(platform, ValueId::fact(platform, sealed.tx(), sealed.unit(), sealed.attribute()), blob).await.map_err(shown)?;
            let seed = plain.fact(FactType::Bytes).map_err(shown)?.bytes_or(String::from("the opened secret is no bytes"))?.to_vec();
            let public = OriginKey::public_of(&seed).map_err(shown)?;
            let by_public = Asked::<KeyRow<Marked>>::of().map_err(shown)?.equals(KeyColumn::Public, Cell::Bytes(public.to_vec()));
            let rows: Vec<KeyRow<Marked>> = live.select(writer, &by_public).await.map_err(shown)?;
            let [operator] = rows.as_slice() else { return Err(format!("want one key row of the operator, got {}", rows.len())) };
            let operator = operator.public();
            let place = Place::new(platform, KeyIds::new(operator.origin(), operator.id(), operator.agent()), id::issue());
            let signing = OriginKey::new(|named| place.key().named(named), &seed).map_err(shown)?;
            let change = Changing::new(product).stating(State::Closing.stated().map_err(shown)?);
            let command = Command::new(place.signer(signing, id::issue()).map_err(shown)?, String::from("closes the product"), Vec::new()).map_err(shown)?.changing(change);
            match writer.apply(command).await.map_err(shown)? {
                Outcome::Applied(_done) => Ok(()),
                Outcome::Refused(done) => Err(format!("the closing act was refused: {done:?}")),
                Outcome::Repeated(done) => Err(format!("the closing act was a repeat: {done:?}")),
                Outcome::Unproven(refusal) => Err(format!("the closing act was unproven: {refusal:?}")),
            }
        })
    }
}

/// The front's binary, built once by the workspace's own cargo in the profile this test was built in: the binary stays in the `front`
/// package, and this crate's tests speak to it over the wire.
fn front_binary() -> Result<std::path::PathBuf, String> {
    static BUILT: std::sync::OnceLock<Result<std::path::PathBuf, String>> = std::sync::OnceLock::new();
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

/// One HTTP reply: its status and its JSON.
#[derive(Debug)]
struct Reply {
    status: u16,
    body: Value,
}

impl Reply {
    /// The reply must be an applied act.
    fn applied(&self, what: &str) -> Result<(), String> {
        if self.status == 200 && self.body.get("outcome").and_then(Value::as_str) == Some("applied") { Ok(()) } else { Err(format!("{what}: want applied, got {self:?}")) }
    }

    /// The reply must have this status and this code.
    fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), String> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) { Ok(()) } else { Err(format!("{what}: want {status} {code}, got {self:?}")) }
    }

    /// The reply must be a 200 with this text field: the field's text.
    fn text(&self, field: &str, what: &str) -> Result<String, String> {
        if self.status != 200 {
            return Err(format!("{what}: want 200, got {self:?}"));
        }
        self.body.get(field).and_then(Value::as_str).map(String::from).ok_or_else(|| format!("{what}: no text {field} in {self:?}"))
    }
}

/// The front's binary on `Stores`, killed when dropped: what it held in memory goes with it.
struct Server<'a> {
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
    fn start(stores: &'a Stores) -> Result<Self, String> {
        let portal_key = OriginKey::new(|_named| id::issue(), &stores.portal).map_err(shown)?.public();
        let mut child = std::process::Command::new(front_binary()?)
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
    fn platform(&self, method: &str, path: &str, body: &Value) -> Result<Reply, String> {
        let proof = support::project::Portal::of(&self.send("GET", "/v1/platform", None, None)?.body, &self.stores.portal)?.proof(method, path, Some(body))?;
        self.send(method, path, Some(&proof), Some(body))
    }

    /// The platform wall's id, as the front shows it.
    fn platform_wall(&self) -> Result<Uuid, String> {
        id::parse(&self.send("GET", "/v1/platform", None, None)?.text("wall", "the platform's description")?).map_err(shown)
    }

    /// A live wall issued by the front.
    fn issued(&self) -> Result<Uuid, String> {
        id::parse(&self.platform("POST", "/v1/walls", &json!({"environment": "live"}))?.text("wall", "a wall issued")?).map_err(shown)
    }
}

/// A developer started with their organization, under ids issued here and carried to the front.
#[derive(Debug, Clone)]
struct Owner {
    developer: Uuid,
    organization: Uuid,
}

impl Owner {
    fn started(server: &Server<'_>) -> Result<Self, String> {
        let owner = Self { developer: id::issue(), organization: id::issue() };
        let body = json!({"account": "dev@example.test", "organization": "Notes Inc", "carried": {"developer": owner.developer.to_string(), "organization": owner.organization.to_string()}});
        let _started = server.platform("POST", "/v1/platform/developer", &body)?.text("developer", "the developer started")?;
        Ok(owner)
    }
}

/// A product whose project wall the developer founded with a key of their own, and that key, which no delete of the front ends.
struct Product {
    product: Uuid,
    project: Uuid,
    agent: Uuid,
    origin: Uuid,
    key: Uuid,
    seed: Vec<u8>,
}

impl Product {
    /// A product of `owner`'s organization named `name`, its project wall founded by a key drawn here.
    fn founded(server: &Server<'_>, owner: Owner, name: &str) -> Result<Self, String> {
        let project = server.issued()?;
        let founder = Founder::of(project).map_err(shown)?;
        let (agent, origin, key, seed) = (founder.agent(), id::issue(), id::issue(), secret());
        let made = Self { product: id::issue(), project, agent, origin, key, seed };
        let first = made.signing()?;
        let public = first.0;
        let founding = founder.command(first.1, "founds the wall", &[contract::state::declared(STATE).map_err(shown)?]).map_err(shown)?;
        let wall = json!({
            "wall": project.to_string(),
            "command": base64(&Command::encode(&founding).map_err(shown)?),
            "key": {"origin": origin.to_string(), "id": key.to_string(), "agent": agent.to_string(), "public": base64(&public)},
        });
        let body = json!({"developer": owner.developer.to_string(), "organization": owner.organization.to_string(), "name": name, "product": made.product.to_string(), "project": wall});
        let _created = server.platform("POST", PRODUCTS, &body)?.text("product", "the product founded with the developer's own key")?;
        Ok(made)
    }

    /// The key's public half and a signer of one command on the project wall.
    fn signing(&self) -> Result<([u8; 32], Signer), String> {
        let place = Place::new(self.project, KeyIds::new(self.origin, self.key, self.agent), id::issue());
        let key = OriginKey::new(|named| place.key().named(named), &self.seed).map_err(shown)?;
        let public = key.public().bytes();
        Ok((public, place.signer(key, id::issue()).map_err(shown)?))
    }

    /// A unit of the project's Agent kind started on the project wall, signed by the developer's own key: the front's answer.
    fn write(&self, server: &Server<'_>) -> Result<Reply, String> {
        let kind = Founder::agent_kind(self.project).map_err(shown)?;
        let starting = Starting::of_version(&kind).map_err(shown)?.stating(State::Active.stated().map_err(shown)?);
        let command = Command::new(self.signing()?.1, String::from("starts a unit"), Vec::new()).map_err(shown)?.starting(starting);
        server.send("POST", &format!("/v1/walls/{}/acts", self.project), None, Some(&json!({"command": base64(&Command::encode(&command).map_err(shown)?)})))
    }
}

/// Two products of one owner, each written to once while both are active; then the first's closing recorded while no front runs.
struct Closed {
    platform: Uuid,
    closed: Product,
    open: Product,
}

impl Closed {
    fn made(stores: &Stores) -> Result<Self, String> {
        let (platform, closed, open) = {
            let server = Server::start(stores)?;
            let owner = Owner::started(&server)?;
            let (closed, open) = (Product::founded(&server, owner.clone(), "Notes")?, Product::founded(&server, owner, "Ledger")?);
            closed.write(&server)?.applied("a write to the product before its closing")?;
            open.write(&server)?.applied("a write to the other product before the closing")?;
            (server.platform_wall()?, closed, open)
        };
        stores.closing_recorded(platform, closed.product)?;
        Ok(Self { platform, closed, open })
    }
}

/// A write to a wall of a product whose closing the record holds is refused `ProductNotActive` (JG1577) by the front started after it,
/// though the key that signs it stands; sent twice, it is refused twice.
#[test]
fn enforced_a_write_after_closing_is_refused_product_not_active() -> Result<(), String> {
    let stores = Stores::create()?;
    let scene = Closed::made(&stores)?;
    let server = Server::start(&stores)?;
    scene.closed.write(&server)?.refused(409, NOT_ACTIVE, "a write to the product after its closing")?;
    scene.closed.write(&server)?.refused(409, NOT_ACTIVE, "the same write sent again")
}

/// A write before the closing is applied (`Closed::made`), and the closing applies after it on the platform wall the front reopens; that
/// wall, which no product states, still takes the front's acts after the closing: a developer started and a product recorded.
#[test]
fn correct_a_write_before_closing_is_applied_and_the_platform_wall_still_takes_acts() -> Result<(), String> {
    let stores = Stores::create()?;
    let scene = Closed::made(&stores)?;
    let server = Server::start(&stores)?;
    if server.platform_wall()? != scene.platform {
        return Err(String::from("the front after the closing reopened another platform wall"));
    }
    let owner = Owner { developer: id::issue(), organization: id::issue() };
    let body = json!({"account": "next@example.test", "organization": "Next Inc", "carried": {"developer": owner.developer.to_string(), "organization": owner.organization.to_string()}});
    let _started = server.platform("POST", "/v1/platform/developer", &body)?.text("developer", "a developer started on the platform wall after the closing")?;
    let recorded = json!({"developer": owner.developer.to_string(), "organization": owner.organization.to_string(), "name": "Recorded"});
    let _product = server.platform("POST", PRODUCTS, &recorded)?.text("product", "a product recorded on the platform wall after the closing")?;
    Ok(())
}

/// Another product of the same organization is untouched by the closing: its writes are applied by the front started after it, before
/// and after the closed product's write is refused.
#[test]
fn isolation_another_products_writes_are_untouched() -> Result<(), String> {
    let stores = Stores::create()?;
    let scene = Closed::made(&stores)?;
    let server = Server::start(&stores)?;
    scene.open.write(&server)?.applied("the other product's write after the closing")?;
    scene.closed.write(&server)?.refused(409, NOT_ACTIVE, "the closed product's write")?;
    scene.open.write(&server)?.applied("the other product's write after the closed product's refusal")
}
