//! Format 2 of a wall's export over real HTTP (V2, `contract::export`): `GET /v1/walls/{wall}/exports/{through}?format=2` answers
//! format 1's statements and the wall's signed history through the same act: every block numbered 1 to the act, every head the
//! sealer signed at those numbers, and every sealed transaction with its command hash and leaf, and no command's bytes (docs/defects.md
//! row 119). With no query the answer is format 1 with no history; any other query is refused JG1563. The harness is
//! `wall_export.rs`'s, so the same product is exported. This test's sealer never signs, so the heads it is given are none; each head
//! given is held to the act's range. Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.

use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use contract::place::{KeyIds, Place};
use contract::wire::{Asked, ProofBody, base64};
use engine::command::{Changing, Command, FactAsk, Founding, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use record::fact::Stance;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use support::database::Database;
use test_units::wall::{STATE, active, shown, widest};
use trigger::claim::{Claim, Custom};
use trigger::key::{KeyNamed, OriginKey};
use unit::access::Access;
use unit::agent::Agent;
use unit::records::{Sensitivity, Stateful};
use unit::shelf::{Shelf, Version};

/// The sensitive fact of the wall's Agent kind.
const SECRET: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0e02);

/// The value a unit first states of the sensitive fact.
const FIRST: &str = "first secret of the signed history";

/// The value the unit states of it after.
const SECOND: &str = "second secret of the signed history";

/// The code of a query that names no format.
const QUERY_WRONG: &str = "JG1563";

/// The fields of the history, each once.
const HISTORY_FIELDS: [&str; 3] = ["blocks", "heads", "transactions"];

/// The fields of a sealed transaction, each once: no command's bytes among them.
const TRANSACTION_FIELDS: [&str; 5] = ["command", "id", "leaf", "sequence", "trigger"];

/// The length of 32 bytes as standard base64 text.
const THIRTY_TWO_BYTES: usize = 44;

/// The front's binary on fresh databases and a product folder of its own; killed, then its databases dropped and its folder removed,
/// when the test ends.
struct Server {
    child: Child,
    address: String,
    sealer_key: PathBuf,
    folder: PathBuf,
    portal: Vec<u8>,
    _sandbox: Database,
    _live: Database,
    _keys: Database,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _killed = self.child.kill();
        let _waited = self.child.wait();
        let _removed = std::fs::remove_file(&self.sealer_key);
        let _gone = std::fs::remove_dir_all(&self.folder);
    }
}

/// One HTTP reply: its status and its JSON.
#[derive(Debug)]
struct Reply {
    status: u16,
    body: Value,
}

impl Reply {
    fn given(self, what: &str) -> Result<Value, String> {
        if self.status == 200 { Ok(self.body) } else { Err(format!("{what}: want 200, got {self:?}")) }
    }

    fn id(&self, field: &str, what: &str) -> Result<Uuid, String> {
        match (self.status, self.body.get(field).and_then(Value::as_str)) {
            (200, Some(text)) => id::parse(text).map_err(shown),
            (_, _) => Err(format!("{what}: want 200 and an id {field}, got {self:?}")),
        }
    }
}

/// The front's binary, built once by the workspace's own cargo in this test's profile.
fn front_binary() -> Result<PathBuf, String> {
    static BUILT: std::sync::OnceLock<Result<PathBuf, String>> = std::sync::OnceLock::new();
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
            let dir = exe.parent().and_then(Path::parent).ok_or_else(|| String::from("the test binary has no target folder"))?;
            Ok(dir.join("sreg-front"))
        })
        .clone()
}

fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

impl Server {
    fn start() -> Result<Self, String> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal).map_err(shown)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-history-{}.key", id::issue()));
        let folder = std::env::temp_dir().join(format!("jowgik-front-history-{}", id::issue()));
        std::fs::create_dir_all(&folder).map_err(shown)?;
        let mut child = std::process::Command::new(front_binary()?)
            .envs(support::head_store(&sealer_key)?)
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", sandbox.url())
            .env("SREG_LIVE_URL", live.url())
            .env("SREG_KEYS_URL", keys.url())
            .env("SREG_PORTAL_KEY", base64(&portal_key.bytes()))
            .env("SREG_PRODUCT_DIR", &folder)
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(shown)?;
        let stdout = child.stdout.take().ok_or_else(|| String::from("the front has no stdout"))?;
        let mut line = String::new();
        let _read = BufReader::new(stdout).read_line(&mut line).map_err(shown)?;
        let address = line.trim().strip_prefix("listening ").ok_or_else(|| format!("the front did not listen: {line:?}"))?.to_owned();
        Ok(Self { child, address, sealer_key, folder, portal, _sandbox: sandbox, _live: live, _keys: keys })
    }

    /// One request over its own connection: `proof` in the `jowgik-proof` header, `body` as the exact text sent.
    fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: &str) -> Result<Reply, String> {
        let mut stream = TcpStream::connect(&self.address).map_err(shown)?;
        let mut request = format!("{method} {path} HTTP/1.1\r\nhost: front\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n", body.len());
        if let Some(proof) = proof {
            request.push_str(&format!("jowgik-proof: {proof}\r\n"));
        }
        request.push_str("\r\n");
        request.push_str(body);
        stream.write_all(request.as_bytes()).map_err(shown)?;
        let mut reply = String::new();
        let _read = stream.read_to_string(&mut reply).map_err(shown)?;
        let (head, text) = reply.split_once("\r\n\r\n").ok_or_else(|| format!("no head in {reply:?}"))?;
        let status = head.split(' ').nth(1).ok_or_else(|| format!("no status in {head:?}"))?.parse::<u16>().map_err(shown)?;
        Ok(Reply { status, body: serde_json::from_str(text).map_err(|why| format!("{why}: {text:?}"))? })
    }

    /// A platform request signed by the portal.
    fn platform(&self, method: &str, path: &str, body: &Value) -> Result<Reply, String> {
        let portal = support::project::Portal::of(&self.send("GET", "/v1/platform", None, "")?.body, &self.portal)?;
        let proof = portal.proof(method, path, Some(body))?;
        self.send(method, path, Some(&proof), &body.to_string())
    }
}

/// A key as it signs on one wall.
struct Signing {
    place: Place,
    secret: Vec<u8>,
}

impl Signing {
    fn key(&self) -> Result<OriginKey, String> {
        let ids = self.place.key();
        OriginKey::new(|named| ids.named(named), &self.secret).map_err(shown)
    }

    /// The proof of the wall request `method` `target` with `body`, signed now.
    fn proof(&self, method: &str, target: &str, body: &str) -> Result<Value, String> {
        let key = self.key()?;
        let hash = Asked::Exports.request(self.place.wall(), method, target, body.as_bytes()).map_err(shown)?;
        let made = id::issue();
        let received = Claim::new(&key, |name| self.place.named(made, name), hash, Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)?;
        Ok(ProofBody::shown(&received))
    }

    /// `POST /v1/walls/{wall}/exports` signed by this key.
    fn export(&self, server: &Server) -> Result<Reply, String> {
        let path = format!("/v1/walls/{}/exports", self.place.wall());
        server.send("POST", &path, Some(&self.proof("POST", &path, "{}")?), "{}")
    }

    /// `GET` of `target`, a dump's address with its query, signed by this key over the whole target.
    fn dump(&self, server: &Server, target: &str) -> Result<Reply, String> {
        server.send("GET", target, Some(&self.proof("GET", target, "")?), "")
    }

    /// `command` posted to this key's wall; it must apply.
    fn act(&self, server: &Server, command: &Command, what: &str) -> Result<(), String> {
        let sent = json!({"command": base64(&Command::encode(command).map_err(shown)?)}).to_string();
        let reply = server.send("POST", &format!("/v1/walls/{}/acts", self.place.wall()), None, &sent)?;
        if reply.status == 200 && reply.body.get("outcome").and_then(Value::as_str) == Some("applied") { Ok(()) } else { Err(format!("{what}: want applied, got {reply:?}")) }
    }

    fn command(&self, reason: &str) -> Result<Command, String> {
        let signer = self.place.signer(self.key()?, id::issue()).map_err(shown)?;
        Command::new(signer, String::from(reason), Vec::new()).map_err(shown)
    }
}

/// The Agent kind of the wall: its state and the sensitive fact.
fn kind(wall: Uuid) -> Result<Version<Agent>, String> {
    let body = Agent::new(STATE, "active", Sensitivity::NotSensitive, Access::Open).map_err(shown)?.with(SECRET, Sensitivity::Sensitive).map_err(shown)?;
    Ok(Shelf::<Agent>::of(wall).declared("Agent", body).map_err(shown)?.1)
}

/// A product whose project wall the developer's own key founds with the Agent kind, and a unit of it that states the sensitive fact
/// twice: the wall's key.
fn product(server: &Server) -> Result<Signing, String> {
    let started = server.platform("POST", "/v1/platform/developer", &json!({"account": "history@example.test", "organization": "History Inc"}))?;
    let (developer, organization) = (started.id("developer", "the developer started")?, started.id("organization", "the developer started")?);
    let wall = server.platform("POST", "/v1/walls", &json!({"environment": "live"}))?.id("wall", "the project wall issued")?;
    let first = Starting::of_version(&kind(wall)?).map_err(shown)?;
    let own = Signing { place: Place::new(wall, KeyIds::new(id::issue(), id::issue(), first.unit()), id::issue()), secret: secret() };
    let state = FactDeclaration::parse(&STATE.to_string(), &widest(FactType::Text)).map_err(shown)?;
    let sealed = FactDeclaration::parse(&SECRET.to_string(), &widest(FactType::Text)).map_err(shown)?;
    let carried = Carried::declared(wall, &kind(wall)?, [&state, &sealed]).map_err(shown)?;
    let signer = own.place.signer(own.key()?, id::issue()).map_err(shown)?;
    let mut founding = Founding::new(signer, String::from("founds the wall of the signed history"), first, &carried).map_err(shown)?.declaring(state).declaring(sealed);
    for operation in engine::grant::operations() {
        founding = founding.granting(operation);
    }
    let command = Command::try_from(founding).map_err(shown)?;
    let ids = own.place.key();
    let project = json!({
        "wall": wall.to_string(),
        "command": base64(&Command::encode(&command).map_err(shown)?),
        "key": {
            "origin": ids.named(KeyNamed::Origin).to_string(),
            "id": ids.named(KeyNamed::Id).to_string(),
            "agent": ids.named(KeyNamed::Agent).to_string(),
            "public": base64(&own.key()?.public().bytes()),
        },
    });
    let asked = json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "Histories", "project": project});
    let _product = server.platform("POST", "/v1/platform/products", &asked)?.id("product", "the product made")?;
    let starting = Starting::of_version(&kind(wall)?).map_err(shown)?.stating(active()?).stating(FactAsk::new(SECRET, FactValue::text(FIRST).map_err(shown)?, Stance::Assert));
    let unit = starting.unit();
    own.act(server, &own.command("starts a unit stating the secret")?.starting(starting), "the start")?;
    let change = Changing::new(unit).stating(FactAsk::new(SECRET, FactValue::text(SECOND).map_err(shown)?, Stance::Assert));
    own.act(server, &own.command("states the secret again")?.changing(change), "the change")?;
    Ok(own)
}

/// The list `field` of `value`.
fn list<'a>(value: &'a Value, field: &str) -> Result<&'a Vec<Value>, String> {
    value.get(field).and_then(Value::as_array).ok_or_else(|| format!("no list {field} in {value}"))
}

/// The whole number `field` of `value`.
fn number(value: &Value, field: &str) -> Result<i64, String> {
    value.get(field).and_then(Value::as_i64).ok_or_else(|| format!("no number {field} in {value}"))
}

/// The field names of the object `value`, sorted.
fn fields(value: &Value) -> Result<Vec<&str>, String> {
    let mut names: Vec<&str> = value.as_object().ok_or_else(|| format!("no object: {value}"))?.keys().map(String::as_str).collect();
    names.sort_unstable();
    Ok(names)
}

/// Whether `value`'s field `field` is 32 bytes as base64 text.
fn thirty_two(value: &Value, field: &str) -> bool {
    value.get(field).and_then(Value::as_str).is_some_and(|text| text.len() == THIRTY_TWO_BYTES)
}

/// Format 2 holds format 1's statements and the signed history through the dump's act: each block from 1 to the act once and in
/// order, each head given within that range, and each sealed transaction, the founding, the start and the change among them, with
/// its block's number, its trigger, its command hash and its leaf and no other field; no command's bytes and no sensitive value's
/// plaintext are in the history.
#[test]
fn audited_format_two_holds_every_block_head_and_transaction_and_no_command_bytes() -> Result<(), String> {
    let server = Server::start()?;
    let own = product(&server)?;
    let download = String::from(own.export(&server)?.given("the export")?.get("download").and_then(Value::as_str).ok_or_else(|| String::from("no download"))?);
    let through: i64 = download.rsplit('/').next().ok_or_else(|| format!("no number in {download}"))?.parse().map_err(shown)?;
    let one = own.dump(&server, &download)?.given("format 1")?;
    if number(&one, "format")? != 1 || one.get("history").is_some() {
        return Err(format!("no query: want format 1 with no history, got {one}"));
    }
    let two = own.dump(&server, &format!("{download}?format=2"))?.given("format 2")?;
    if number(&two, "format")? != 2 || number(&two, "through")? != through || two.get("statements") != one.get("statements") {
        return Err(format!("format=2: want format 2 through {through} with format 1's statements, got {two}"));
    }
    let history = two.get("history").ok_or_else(|| format!("format 2 has no history: {two}"))?;
    if fields(history)? != HISTORY_FIELDS {
        return Err(format!("the history: want {HISTORY_FIELDS:?} and no other field, got {history}"));
    }
    let blocks: Vec<i64> = list(history, "blocks")?.iter().map(|block| number(block, "sequence")).collect::<Result<_, _>>()?;
    let wanted: Vec<i64> = (1..=through).collect();
    if blocks != wanted || !list(history, "blocks")?.iter().all(|block| thirty_two(block, "head") && thirty_two(block, "wall_root")) {
        return Err(format!("the blocks: want each of 1 to {through} once, in order, with its head and root, got {history}"));
    }
    for head in list(history, "heads")? {
        let at = number(head, "number")?;
        if !(1..=through).contains(&at) || head.get("signature").and_then(Value::as_str).is_none() {
            return Err(format!("a head: want a signed head numbered 1 to {through}, got {head}"));
        }
    }
    let transactions = list(history, "transactions")?;
    let mut sequences = BTreeSet::new();
    for transaction in transactions {
        if fields(transaction)? != TRANSACTION_FIELDS || !thirty_two(transaction, "command") || !thirty_two(transaction, "leaf") {
            return Err(format!("a transaction: want {TRANSACTION_FIELDS:?}, a 32-byte command hash and leaf, no command bytes, got {transaction}"));
        }
        let at = number(transaction, "sequence")?;
        if !(1..=through).contains(&at) || !sequences.insert(at) {
            return Err(format!("a transaction: want its own block numbered 1 to {through}, got {transaction}"));
        }
    }
    if transactions.len() < 3 {
        return Err(format!("the transactions: want the founding, the start and the change at least, got {transactions:?}"));
    }
    let shown_history = history.to_string();
    for plain in [FIRST, SECOND] {
        if shown_history.contains(plain) || shown_history.contains(&base64(plain.as_bytes())) {
            return Err(format!("the history holds the plaintext {plain:?}"));
        }
    }
    Ok(())
}

/// A query that names no format is refused JG1563, and so is a format the route does not have.
#[test]
fn correct_a_query_naming_no_format_is_refused() -> Result<(), String> {
    let server = Server::start()?;
    let own = product(&server)?;
    let download = String::from(own.export(&server)?.given("the export")?.get("download").and_then(Value::as_str).ok_or_else(|| String::from("no download"))?);
    for query in ["format=3", "form=2", "format"] {
        let refused = own.dump(&server, &format!("{download}?{query}"))?;
        if refused.body.get("code").and_then(Value::as_str) != Some(QUERY_WRONG) {
            return Err(format!("?{query}: want {QUERY_WRONG}, got {refused:?}"));
        }
    }
    Ok(())
}
