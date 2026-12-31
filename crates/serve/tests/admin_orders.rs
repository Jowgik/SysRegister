//! The stop and the restore of a product on the order of the platform's administration (ADR 0017, point 1: "Stopped: entered by a close,
//! a delete, an admin's order or a policy violation; left by a restore, a payment or an admin's order"; point 3: "Restore: by the owner or
//! an admin"; design.md section 8: "Jowgik holds admin privilege over every organization"), over real HTTP. The administration's routes
//! are proven by the portal's proof on the platform wall alone and read no owner: the body names why, never who. Each product here is
//! recorded without a wall, so its stop and its restore end and make no key. Tests use no assert macro (clippy.toml): each returns
//! `Result<(), Failure>`.

use base::id::{self, Uuid};
use contract::wire::base64;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Stdio};
use support::database::Database;
use support::failure::Failure;
use trigger::key::OriginKey;

/// The front's code of a body that is not the JSON its route takes (`Refusal::BodyNotJson`).
const BODY_NOT_JSON: &str = "JG1502";
/// The front's code of a platform request with no proof (`Refusal::ProofMissing`).
const PROOF_MISSING: &str = "JG1513";
/// The front's code of a product the platform does not hold (`Refusal::ProductUnknown`).
const PRODUCT_UNKNOWN: &str = "JG1516";
/// The front's code of a restore of a product that is not stopped (`Refusal::ProductNotStopped`).
const NOT_STOPPED: &str = "JG1624";

/// The route of the products.
const PRODUCTS: &str = "/v1/platform/products";

/// Why the administration orders, as its body states it.
const REASON: &str = "a policy violation: the product sends mail to people who never asked for it";

/// A secret of 32 bytes from two issued ids.
fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// The databases, the head store's settings and the portal's secret a front runs on.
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
    fn create() -> Result<Self, Failure> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-admin-orders-{}.key", id::issue()));
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(|why| Failure::file(&sealer_key, why))?;
        Ok(Self { sandbox, live, keys, sealer_key, environment, portal: secret() })
    }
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
    /// The reply must have this status and this code.
    fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), Failure> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) { Ok(()) } else { Err(Failure::unequal("the refusal", &(status, code), self).within(what)) }
    }

    /// The reply must be a 200 with this text field: the field's text.
    fn text(&self, field: &str, what: &str) -> Result<String, Failure> {
        if self.status != 200 {
            return Err(Failure::unequal("the status", &200, self).within(what));
        }
        self.body.get(field).and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing("text field", self).within(field).within(what))
    }

    /// The reply must be a 200 that answers `product` in `state`.
    fn stands(&self, product: Uuid, state: &str, what: &str) -> Result<(), Failure> {
        let (answered, stood) = (self.text("product", what)?, self.text("state", what)?);
        if answered == product.to_string() && stood == state { Ok(()) } else { Err(Failure::unequal("the product and its state", &(product, state), self).within(what)) }
    }
}

/// The front's binary on `Stores`, killed when dropped.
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
    fn start(stores: &'a Stores) -> Result<Self, Failure> {
        let portal_key = OriginKey::new(|_named| id::issue(), &stores.portal)?.public();
        let mut child = std::process::Command::new(front_binary()?)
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

    /// A platform request signed by the portal: its body as the proof's hash covers it.
    fn platform(&self, method: &str, path: &str, body: &Value) -> Result<Reply, Failure> {
        let proof = support::project::Portal::of(&self.send("GET", "/v1/platform", None, None)?.body, &self.stores.portal)?.proof(method, path, Some(body))?;
        self.send(method, path, Some(&proof), Some(body))
    }

    /// The administration's order `order` (stop or restore) on `product`, for `REASON`.
    fn admin(&self, product: Uuid, order: &str) -> Result<Reply, Failure> {
        self.platform("POST", &format!("{PRODUCTS}/{product}/admin/{order}"), &json!({"reason": REASON}))
    }

    /// The owner's order `order` (stop or restore) on `product`.
    fn owner(&self, product: Uuid, developer: Uuid, order: &str) -> Result<Reply, Failure> {
        self.platform("POST", &format!("{PRODUCTS}/{product}/{order}"), &json!({"developer": developer.to_string()}))
    }
}

/// A developer started with their organization, and a product of it recorded without a wall.
#[derive(Debug, Clone)]
struct Owned {
    developer: Uuid,
    product: Uuid,
}

impl Owned {
    fn recorded(server: &Server<'_>) -> Result<Self, Failure> {
        let (developer, organization) = (id::issue(), id::issue());
        let body = json!({"account": "owner@example.test", "organization": "Mail Inc", "carried": {"developer": developer.to_string(), "organization": organization.to_string()}});
        let _started = server.platform("POST", "/v1/platform/developer", &body)?.text("developer", "the owner started")?;
        let recorded = json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "Mailer"});
        let product = id::parse(&server.platform("POST", PRODUCTS, &recorded)?.text("product", "the product recorded")?)?;
        Ok(Self { developer, product })
    }
}

/// The administration stops a product it does not own and restores it, its body naming no developer: the product answers stopped, then
/// active with no key, since it was recorded without a wall.
#[test]
fn enforced_the_administration_stops_and_restores_a_product_it_does_not_own() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let owned = Owned::recorded(&server)?;
    server.admin(owned.product, "stop")?.stands(owned.product, "stopped", "the administration's stop")?;
    let restored = server.admin(owned.product, "restore")?;
    restored.stands(owned.product, "active", "the administration's restore")?;
    match restored.body.get("keys").and_then(Value::as_array) {
        Some(keys) if keys.is_empty() => Ok(()),
        Some(_) | None => Err(Failure::unequal("the keys the restore of a product with no wall answers", "none", &restored)),
    }
}

/// The administration's stop and the owner's restore are one standing: a product the administration stopped is restored by its owner,
/// and one its owner stopped is restored by the administration.
#[test]
fn correct_the_owners_and_the_administrations_orders_move_one_standing() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let owned = Owned::recorded(&server)?;
    server.admin(owned.product, "stop")?.stands(owned.product, "stopped", "the administration's stop")?;
    server.owner(owned.product, owned.developer, "restore")?.stands(owned.product, "active", "the owner's restore after it")?;
    server.owner(owned.product, owned.developer, "stop")?.stands(owned.product, "stopped", "the owner's stop")?;
    server.admin(owned.product, "restore")?.stands(owned.product, "active", "the administration's restore after it")
}

/// A stop of a product stopped already is answered the same; a restore of an active product is refused `ProductNotStopped` (JG1624), so
/// a lost answer is never made good by a second restore.
#[test]
fn correct_a_second_stop_is_answered_the_same_and_a_restore_of_an_active_product_is_refused() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let owned = Owned::recorded(&server)?;
    server.admin(owned.product, "restore")?.refused(409, NOT_STOPPED, "the administration's restore of an active product")?;
    server.admin(owned.product, "stop")?.stands(owned.product, "stopped", "the administration's stop")?;
    server.admin(owned.product, "stop")?.stands(owned.product, "stopped", "the same stop again")?;
    server.admin(owned.product, "restore")?.stands(owned.product, "active", "the restore")?;
    server.admin(owned.product, "restore")?.refused(409, NOT_STOPPED, "the same restore again")
}

/// The administration's route takes its own body: an owner's body, which names a developer, is refused `BodyNotJson` (JG1502), so no
/// developer stands for who orders.
#[test]
fn enforced_an_owners_body_on_the_administrations_route_is_refused() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let owned = Owned::recorded(&server)?;
    let path = format!("{PRODUCTS}/{}/admin/stop", owned.product);
    server.platform("POST", &path, &json!({"developer": owned.developer.to_string()}))?.refused(400, BODY_NOT_JSON, "an owner's body on the administration's stop")
}

/// The administration's orders are proven by the portal's proof alone: one with no proof is refused `ProofMissing` (JG1513), and the
/// product stays active.
#[test]
fn enforced_an_administrations_order_with_no_proof_is_refused() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let owned = Owned::recorded(&server)?;
    let path = format!("{PRODUCTS}/{}/admin/stop", owned.product);
    server.send("POST", &path, None, Some(&json!({"reason": REASON})))?.refused(400, PROOF_MISSING, "the administration's stop with no proof")?;
    server.admin(owned.product, "restore")?.refused(409, NOT_STOPPED, "a restore after the refused stop")
}

/// An order on a product the platform does not hold is refused `ProductUnknown` (JG1516).
#[test]
fn correct_an_administrations_order_on_an_unknown_product_is_refused() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    server.admin(id::issue(), "stop")?.refused(404, PRODUCT_UNKNOWN, "the administration's stop of an unknown product")
}

/// The administration closes a product it does not own: the product answers closed, and the same delete again answers closed without
/// naming a developer.
#[test]
fn correct_the_administration_deletes_a_product_without_its_owner() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let owned = Owned::recorded(&server)?;
    server.admin(owned.product, "delete")?.stands(owned.product, "closed", "the administration's delete")?;
    server.admin(owned.product, "delete")?.stands(owned.product, "closed", "the same delete again")
}
