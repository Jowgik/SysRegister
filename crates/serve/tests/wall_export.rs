//! The export of a wall to plain Postgres over real HTTP (way 1; founder, 2026-11-25: "yes. add export to the portal lane."; contract
//! 18): `POST /v1/walls/{wall}/exports` answers each kind's two tables and the dump's address, and `GET /v1/walls/{wall}/exports/{through}`
//! answers the dump: the tables, each unit's current row with its last value and a history row for each version. A sensitive value is
//! plaintext only for a key of the wall's own; the portal's key, which reads a product's walls, is given the sealed bytes. The export
//! writes no act and no file. The dump's statements are read as the text the answer carries: running them needs a statement sent
//! through `sqlx`, which ban 13's hook (scripts/hooks/rust-bans.py, `PLAIN_BARS`) admits in three named files only. Tests use no
//! assert macro (clippy.toml): each returns `Result<(), String>`.

use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use contract::place::{KeyIds, Place};
use contract::wire::{Asked, ProofBody, base64};
use engine::command::{Changing, Command, FactAsk, Founding, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use record::fact::Stance;
use serde_json::{Value, json};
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
const SECRET: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0e01);

/// The value a unit first states of the sensitive fact.
const FIRST: &str = "first secret of the export";

/// The value the unit states of it after.
const SECOND: &str = "second secret of the export";

/// The code of a number no act of the wall has.
const HEAD_UNKNOWN: &str = "JG1531";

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
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-export-{}.key", id::issue()));
        let folder = std::env::temp_dir().join(format!("jowgik-front-export-{}", id::issue()));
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

    /// The portal's key as it signs on `wall`.
    fn portal_on(&self, wall: Uuid) -> Result<Signing, String> {
        let portal = support::project::Portal::of(&self.send("GET", "/v1/platform", None, "")?.body, &self.portal)?;
        let (place, _key) = portal.signing()?;
        Ok(Signing { place: Place::new(wall, place.key(), place.action()), secret: self.portal.clone() })
    }

    /// Every file under the product's folder, by its path.
    fn files(&self) -> Result<Vec<PathBuf>, String> {
        let mut found = Vec::new();
        let mut open = vec![self.folder.clone()];
        while let Some(dir) = open.pop() {
            for entry in std::fs::read_dir(&dir).map_err(shown)? {
                let path = entry.map_err(shown)?.path();
                if path.is_dir() {
                    open.push(path);
                } else {
                    found.push(path);
                }
            }
        }
        Ok(found)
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

    /// `GET` of a dump's address signed by this key.
    fn dump(&self, server: &Server, download: &str) -> Result<Reply, String> {
        server.send("GET", download, Some(&self.proof("GET", download, "")?), "")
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
/// twice: the wall's key and the unit.
fn product(server: &Server) -> Result<(Signing, Uuid), String> {
    let started = server.platform("POST", "/v1/platform/developer", &json!({"account": "export@example.test", "organization": "Export Inc"}))?;
    let (developer, organization) = (started.id("developer", "the developer started")?, started.id("organization", "the developer started")?);
    let wall = server.platform("POST", "/v1/walls", &json!({"environment": "live"}))?.id("wall", "the project wall issued")?;
    let first = Starting::of_version(&kind(wall)?).map_err(shown)?;
    let own = Signing { place: Place::new(wall, KeyIds::new(id::issue(), id::issue(), first.unit()), id::issue()), secret: secret() };
    let state = FactDeclaration::parse(&STATE.to_string(), &widest(FactType::Text)).map_err(shown)?;
    let sealed = FactDeclaration::parse(&SECRET.to_string(), &widest(FactType::Text)).map_err(shown)?;
    let carried = Carried::declared(wall, &kind(wall)?, [&state, &sealed]).map_err(shown)?;
    let signer = own.place.signer(own.key()?, id::issue()).map_err(shown)?;
    let mut founding = Founding::new(signer, String::from("founds the exported wall"), first, &carried).map_err(shown)?.declaring(state).declaring(sealed);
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
    let asked = json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "Exports", "project": project});
    let _product = server.platform("POST", "/v1/platform/products", &asked)?.id("product", "the product made")?;
    let starting = Starting::of_version(&kind(wall)?).map_err(shown)?.stating(active()?).stating(FactAsk::new(SECRET, FactValue::text(FIRST).map_err(shown)?, Stance::Assert));
    let unit = starting.unit();
    own.act(server, &own.command("starts a unit stating the secret")?.starting(starting), "the start")?;
    let change = Changing::new(unit).stating(FactAsk::new(SECRET, FactValue::text(SECOND).map_err(shown)?, Stance::Assert));
    own.act(server, &own.command("states the secret again")?.changing(change), "the change")?;
    Ok((own, unit))
}

fn text_of<'a>(value: &'a Value, field: &str) -> Result<&'a str, String> {
    value.get(field).and_then(Value::as_str).ok_or_else(|| format!("no text {field} in {value}"))
}

/// The dump's statements, as its answer lists them.
fn statements(answer: &Value) -> Result<Vec<String>, String> {
    answer.get("statements").and_then(Value::as_array).ok_or_else(|| format!("no statements in {answer}"))?.iter().map(|one| one.as_str().map(String::from).ok_or_else(|| format!("a statement is no text: {one}"))).collect()
}

/// The statements that make `table` (`CREATE`) or write its rows (`INSERT`), as sea-query writes a table's quoted name.
fn of_table<'a>(statements: &'a [String], verb: &str, table: &str) -> Vec<&'a str> {
    let named = format!("\"{table}\" (");
    statements.iter().map(String::as_str).filter(|statement| statement.starts_with(verb) && statement.contains(&named)).collect()
}

/// The literal sea-query writes for a text value.
fn quoted(text: &str) -> String {
    format!("'{text}'")
}

/// The export answers the kind's tables and the dump's address; the dump, read by the wall's own key, makes the tables the answer
/// names, writes the unit's current row with its last value opened and a history row for each of its versions with the value of each.
#[test]
fn correct_the_dump_holds_the_tables_the_current_rows_and_every_version() -> Result<(), String> {
    let server = Server::start()?;
    let (own, unit) = product(&server)?;
    let answer = own.export(&server)?.given("the export")?;
    let tables = answer.get("tables").and_then(Value::as_array).ok_or_else(|| format!("no tables in {answer}"))?;
    let [agent] = tables.as_slice() else {
        return Err(format!("the export: want the one kind Agent, got {tables:?}"));
    };
    if text_of(agent, "kind")? != "Agent" || text_of(agent, "table")? != "kind_1" || text_of(agent, "historyTable")? != "kind_1_history" {
        return Err(format!("the Agent kind's tables: want kind_1 and kind_1_history, got {agent}"));
    }
    if agent.get("rows").and_then(Value::as_i64) != Some(2) {
        return Err(format!("the Agent kind's rows: want the founding agent and the unit, got {agent}"));
    }
    let download = text_of(&answer, "download")?;
    if !download.starts_with(&format!("/v1/walls/{}/exports/", own.place.wall())) {
        return Err(format!("the download: want the wall's dump route, got {download}"));
    }
    let dump = own.dump(&server, download)?.given("the dump by the wall's key")?;
    if dump.get("format").and_then(Value::as_i64) != Some(1) || text_of(&dump, "wall")? != own.place.wall().to_string() {
        return Err(format!("the dump: want format 1 of the wall, got {dump}"));
    }
    let held = statements(&dump)?;
    for table in ["kinds", "facts", "kind_1", "kind_1_history"] {
        if of_table(&held, "CREATE TABLE", table).len() != 1 {
            return Err(format!("the dump: want one creation of {table}, got {held:?}"));
        }
    }
    let column = format!("\"{SECRET}\"");
    if !of_table(&held, "CREATE TABLE", "kind_1").iter().all(|made| made.contains(&format!("{column} text"))) {
        return Err(format!("the current table: want the sensitive fact a text column, got {held:?}"));
    }
    let (unit_text, first, second) = (quoted(&unit.to_string()), quoted(FIRST), quoted(SECOND));
    let current = of_table(&held, "INSERT", "kind_1").join(";\n");
    if !current.contains(&unit_text) || !current.contains(&second) || current.contains(&first) {
        return Err(format!("the unit's current row: want its last value opened and no earlier one, got {current}"));
    }
    let history = of_table(&held, "INSERT", "kind_1_history").join(";\n");
    if !history.contains(&unit_text) || !history.contains(&first) || !history.contains(&second) {
        return Err(format!("the unit's history: want both versions with their values, got {history}"));
    }
    Ok(())
}

/// The portal's key reads a product's wall, but no sensitive value of it opened: its dump holds the sealed bytes in a bytea column
/// and neither value's plaintext; the wall's own key is given the value opened.
#[test]
fn private_a_sensitive_value_is_plaintext_only_under_the_walls_own_key() -> Result<(), String> {
    let server = Server::start()?;
    let (own, unit) = product(&server)?;
    let download = String::from(text_of(&own.export(&server)?.given("the export")?, "download")?);
    let portal = server.portal_on(own.place.wall())?;
    let held = statements(&portal.dump(&server, &download)?.given("the dump by the portal's key")?)?;
    let joined = held.join(";\n");
    for plain in [FIRST, SECOND] {
        let hex: String = plain.as_bytes().iter().map(|byte| format!("{byte:02X}")).collect();
        if joined.contains(plain) || joined.contains(&hex) {
            return Err(format!("the portal's dump holds the plaintext {plain:?}"));
        }
    }
    let column = format!("\"{SECRET}\"");
    if !of_table(&held, "CREATE TABLE", "kind_1").iter().all(|made| made.contains(&format!("{column} bytea"))) {
        return Err(format!("the portal's current table: want the sensitive fact a bytea column of sealed bytes, got {held:?}"));
    }
    let current = of_table(&held, "INSERT", "kind_1").join(";\n");
    if !current.contains(&quoted(&unit.to_string())) || !current.contains("'\\x") {
        return Err(format!("the unit's current row for the portal: want the sealed bytes, got {current}"));
    }
    let opened = statements(&own.dump(&server, &download)?.given("the dump by the wall's key")?)?.join(";\n");
    if !opened.contains(&quoted(SECOND)) {
        return Err(String::from("the wall's own key: want its dump to hold the value opened"));
    }
    Ok(())
}

/// The export and the dump write nothing: the wall's last act is the same before and after, so the same address answers the same
/// statements; the product's folder holds no file but the usage ledger's; and an address past the wall's last act is refused.
#[test]
fn immutable_the_export_writes_no_act_and_no_file() -> Result<(), String> {
    let server = Server::start()?;
    let (own, _unit) = product(&server)?;
    let first = own.export(&server)?.given("the first export")?;
    let download = String::from(text_of(&first, "download")?);
    let once = statements(&own.dump(&server, &download)?.given("the first dump")?)?;
    let again = own.export(&server)?.given("the second export")?;
    if text_of(&again, "download")? != download {
        return Err(format!("the second export: want the same last act {download}, got {again}"));
    }
    let twice = statements(&own.dump(&server, &download)?.given("the second dump")?)?;
    if once != twice {
        return Err(String::from("the dump: want the same statements at the same address"));
    }
    let usage = server.folder.join("usage");
    let files = server.files()?;
    if let Some(kept) = files.iter().find(|file| !file.starts_with(&usage)) {
        return Err(format!("the product's folder: want no file but the usage ledger's, got {kept:?} among {files:?}"));
    }
    let through: i64 = download.rsplit('/').next().ok_or_else(|| format!("no number in {download}"))?.parse().map_err(shown)?;
    let past = format!("/v1/walls/{}/exports/{}", own.place.wall(), through.checked_add(1).ok_or_else(|| String::from("the number overflows"))?);
    let refused = own.dump(&server, &past)?;
    if refused.status != 404 || refused.body.get("code").and_then(Value::as_str) != Some(HEAD_UNKNOWN) {
        return Err(format!("a dump past the last act: want 404 {HEAD_UNKNOWN}, got {refused:?}"));
    }
    Ok(())
}
