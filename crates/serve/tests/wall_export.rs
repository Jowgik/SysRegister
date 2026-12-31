//! The export of a wall to plain Postgres over real HTTP (way 1; founder, 2026-11-25: "yes. add export to the portal lane."; contract
//! 18): `POST /v1/walls/{wall}/exports` answers each kind's two tables and the dump's address, and `GET /v1/walls/{wall}/exports/{through}`
//! answers the dump: the tables, each unit's current row with its last value and a history row for each version. A sensitive value is
//! plaintext only for a key of the wall's own; the portal's key, which reads a product's walls, is given the sealed bytes. The export
//! writes no act and no file. The dump's statements are read as the text the answer carries: running them needs a statement sent
//! through `sqlx`, which ban 13's hook (scripts/hooks/rust-bans.py, `PLAIN_BARS`) admits in three named files only. Tests use no
//! assert macro (clippy.toml): each returns `Result<(), Failure>`.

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
use support::failure::Failure;
use test_units::wall::{STATE, active, widest};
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
    fn given(self, what: &str) -> Result<Value, Failure> {
        if self.status == 200 { Ok(self.body) } else { Err(Failure::unequal("the status", &200, &self).within(what)) }
    }

    fn id(&self, field: &str, what: &str) -> Result<Uuid, Failure> {
        match (self.status, self.body.get(field).and_then(Value::as_str)) {
            (200, Some(text)) => Ok(id::parse(text)?),
            (_, _) => Err(Failure::unequal("the status and the id field", &(200, field), self).within(what)),
        }
    }
}

/// The front's binary, built once by the workspace's own cargo in this test's profile.
fn front_binary() -> Result<PathBuf, Failure> {
    static BUILT: std::sync::OnceLock<Result<PathBuf, Failure>> = std::sync::OnceLock::new();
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
        let dir = exe.parent().and_then(Path::parent).ok_or_else(|| Failure::missing("target folder of the test binary", &exe))?;
        Ok(dir.join("sreg-front"))
    };
    match BUILT.get_or_init(built) {
        Ok(binary) => Ok(binary.clone()),
        Err(why) => Err(Failure::missing("built binary of the front", why)),
    }
}

fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

impl Server {
    fn start() -> Result<Self, Failure> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let portal = secret();
        let portal_key = OriginKey::new(|_named| id::issue(), &portal)?.public();
        let sealer_key = std::env::temp_dir().join(format!("jowgik-front-export-{}.key", id::issue()));
        let folder = std::env::temp_dir().join(format!("jowgik-front-export-{}", id::issue()));
        std::fs::create_dir_all(&folder).map_err(|why| Failure::file(&folder, why))?;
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
            .spawn()?;
        let stdout = child.stdout.take().ok_or_else(|| Failure::missing("stdout", &child))?;
        let mut printed = String::new();
        let _read = BufReader::new(stdout).read_line(&mut printed)?;
        let address = printed.trim().strip_prefix("listening ").ok_or_else(|| Failure::missing("address the front listens on", &printed))?.to_owned();
        Ok(Self { child, address, sealer_key, folder, portal, _sandbox: sandbox, _live: live, _keys: keys })
    }

    /// One request over its own connection: `proof` in the `jowgik-proof` header, `body` as the exact text sent.
    fn send(&self, method: &str, path: &str, proof: Option<&Value>, body: &str) -> Result<Reply, Failure> {
        let mut stream = TcpStream::connect(&self.address)?;
        let mut request = format!("{method} {path} HTTP/1.1\r\nhost: front\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n", body.len());
        if let Some(proof) = proof {
            let header = format!("jowgik-proof: {proof}\r\n");
            request.push_str(&header);
        }
        request.push_str("\r\n");
        request.push_str(body);
        stream.write_all(request.as_bytes())?;
        let mut reply = String::new();
        let _read = stream.read_to_string(&mut reply)?;
        let (head, text) = reply.split_once("\r\n\r\n").ok_or_else(|| Failure::missing("head", &reply))?;
        let status = head.split(' ').nth(1).ok_or_else(|| Failure::missing("status", head))?.parse::<u16>()?;
        Ok(Reply { status, body: serde_json::from_str(text).map_err(|why| Failure::from(why).within(text))? })
    }

    /// A platform request signed by the portal.
    fn platform(&self, method: &str, path: &str, body: &Value) -> Result<Reply, Failure> {
        let portal = support::project::Portal::of(&self.send("GET", "/v1/platform", None, "")?.body, &self.portal)?;
        let proof = portal.proof(method, path, Some(body))?;
        self.send(method, path, Some(&proof), &body.to_string())
    }

    /// The portal's key as it signs on `wall`.
    fn portal_on(&self, wall: Uuid) -> Result<Signing, Failure> {
        let portal = support::project::Portal::of(&self.send("GET", "/v1/platform", None, "")?.body, &self.portal)?;
        let (place, _key) = portal.signing()?;
        Ok(Signing { place: Place::new(wall, place.key(), place.action()), secret: self.portal.clone() })
    }

    /// Every file under the product's folder, by its path.
    fn files(&self) -> Result<Vec<PathBuf>, Failure> {
        let mut found = Vec::new();
        let mut open = vec![self.folder.clone()];
        while let Some(dir) = open.pop() {
            for entry in std::fs::read_dir(&dir).map_err(|why| Failure::file(&dir, why))? {
                let path = entry.map_err(|why| Failure::file(&dir, why))?.path();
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
    fn key(&self) -> Result<OriginKey, Failure> {
        let ids = self.place.key();
        Ok(OriginKey::new(|named| ids.named(named), &self.secret)?)
    }

    /// The proof of the wall request `method` `target` with `body`, signed now.
    fn proof(&self, method: &str, target: &str, body: &str) -> Result<Value, Failure> {
        let key = self.key()?;
        let hash = Asked::Exports.request(self.place.wall(), method, target, body.as_bytes())?;
        let made = id::issue();
        let received = Claim::new(&key, |name| self.place.named(made, &name), hash, Custom::Absent)?.sign(&key)?;
        Ok(ProofBody::shown(&received))
    }

    /// `POST /v1/walls/{wall}/exports` signed by this key.
    fn export(&self, server: &Server) -> Result<Reply, Failure> {
        let path = format!("/v1/walls/{}/exports", self.place.wall());
        server.send("POST", &path, Some(&self.proof("POST", &path, "{}")?), "{}")
    }

    /// `GET` of a dump's address signed by this key.
    fn dump(&self, server: &Server, download: &str) -> Result<Reply, Failure> {
        server.send("GET", download, Some(&self.proof("GET", download, "")?), "")
    }

    /// `command` posted to this key's wall; it must apply.
    fn act(&self, server: &Server, command: &Command, what: &str) -> Result<(), Failure> {
        let sent = json!({"command": base64(&Command::encode(command)?)}).to_string();
        let reply = server.send("POST", &format!("/v1/walls/{}/acts", self.place.wall()), None, &sent)?;
        if reply.status == 200 && reply.body.get("outcome").and_then(Value::as_str) == Some("applied") { Ok(()) } else { Err(Failure::unequal("the outcome", "applied", &reply).within(what)) }
    }

    fn command(&self, reason: &str) -> Result<Command, Failure> {
        let signer = self.place.signer(self.key()?, id::issue())?;
        Ok(Command::new(signer, String::from(reason), Vec::new())?)
    }
}

/// The Agent kind of the wall: its state and the sensitive fact.
fn kind(wall: Uuid) -> Result<Version<Agent>, Failure> {
    let body = Agent::new(STATE, "active", Sensitivity::NotSensitive, Access::Open)?.with(SECRET, Sensitivity::Sensitive)?;
    Ok(Shelf::<Agent>::of(wall).declared("Agent", body)?.1)
}

/// A product whose project wall the developer's own key founds with the Agent kind, and a unit of it that states the sensitive fact
/// twice: the wall's key and the unit.
fn product(server: &Server) -> Result<(Signing, Uuid), Failure> {
    let started = server.platform("POST", "/v1/platform/developer", &json!({"account": "export@example.test", "organization": "Export Inc"}))?;
    let (developer, organization) = (started.id("developer", "the developer started")?, started.id("organization", "the developer started")?);
    let wall = server.platform("POST", "/v1/walls", &json!({"environment": "live"}))?.id("wall", "the project wall issued")?;
    let first = Starting::of_version(&kind(wall)?)?;
    let own = Signing { place: Place::new(wall, KeyIds::new(id::issue(), id::issue(), first.unit()), id::issue()), secret: secret() };
    let state = FactDeclaration::parse(&STATE.to_string(), &widest(&FactType::Text))?;
    let sealed = FactDeclaration::parse(&SECRET.to_string(), &widest(&FactType::Text))?;
    let carried = Carried::declared(wall, &kind(wall)?, [&state, &sealed])?;
    let signer = own.place.signer(own.key()?, id::issue())?;
    let mut founding = Founding::new(signer, String::from("founds the exported wall"), first, &carried)?.declaring(state).declaring(sealed);
    for operation in engine::grant::operations() {
        founding = founding.granting(operation);
    }
    let command = Command::try_from(founding)?;
    let ids = own.place.key();
    let project = json!({
        "wall": wall.to_string(),
        "command": base64(&Command::encode(&command)?),
        "key": {
            "origin": ids.named(&KeyNamed::Origin).to_string(),
            "id": ids.named(&KeyNamed::Id).to_string(),
            "agent": ids.named(&KeyNamed::Agent).to_string(),
            "public": base64(&own.key()?.public().bytes()),
        },
    });
    let asked = json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "Exports", "project": project});
    let _product = server.platform("POST", "/v1/platform/products", &asked)?.id("product", "the product made")?;
    let starting = Starting::of_version(&kind(wall)?)?.stating(active()?).stating(FactAsk::new(SECRET, FactValue::text(FIRST)?, Stance::Assert));
    let unit = starting.unit();
    own.act(server, &own.command("starts a unit stating the secret")?.starting(starting), "the start")?;
    let change = Changing::new(unit).stating(FactAsk::new(SECRET, FactValue::text(SECOND)?, Stance::Assert));
    own.act(server, &own.command("states the secret again")?.changing(change), "the change")?;
    Ok((own, unit))
}

fn text_of<'a>(value: &'a Value, field: &str) -> Result<&'a str, Failure> {
    value.get(field).and_then(Value::as_str).ok_or_else(|| Failure::missing("text field", value).within(field))
}

/// The dump's statements, as its answer lists them.
fn statements(answer: &Value) -> Result<Vec<String>, Failure> {
    answer.get("statements").and_then(Value::as_array).ok_or_else(|| Failure::missing("statements", answer))?.iter().map(|one| one.as_str().map(String::from).ok_or_else(|| Failure::missing("text of a statement", one))).collect()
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
fn correct_the_dump_holds_the_tables_the_current_rows_and_every_version() -> Result<(), Failure> {
    let server = Server::start()?;
    let (own, unit) = product(&server)?;
    let answer = own.export(&server)?.given("the export")?;
    let tables = answer.get("tables").and_then(Value::as_array).ok_or_else(|| Failure::missing("tables", &answer))?;
    let [agent] = tables.as_slice() else {
        return Err(Failure::unequal("the kinds of the export, one alone", "Agent", tables));
    };
    if text_of(agent, "kind")? != "Agent" || text_of(agent, "table")? != "kind_1" || text_of(agent, "historyTable")? != "kind_1_history" {
        return Err(Failure::unequal("the kind and its two tables", &("Agent", "kind_1", "kind_1_history"), agent));
    }
    if agent.get("rows").and_then(Value::as_i64) != Some(2) {
        return Err(Failure::unequal("the count of the Agent kind's rows, the founding agent and the unit", &2, agent));
    }
    let download = text_of(&answer, "download")?;
    let route = format!("/v1/walls/{}/exports/", own.place.wall());
    if !download.starts_with(&route) {
        return Err(Failure::unequal("the start of the download, the wall's dump route", &route, download));
    }
    let dump = own.dump(&server, download)?.given("the dump by the wall's key")?;
    if dump.get("format").and_then(Value::as_i64) != Some(1) || text_of(&dump, "wall")? != own.place.wall().to_string() {
        return Err(Failure::unequal("the dump's format and its wall", &(1, own.place.wall()), &dump));
    }
    let held = statements(&dump)?;
    for table in ["kinds", "facts", "kind_1", "kind_1_history"] {
        if of_table(&held, "CREATE TABLE", table).len() != 1 {
            return Err(Failure::unequal("the count of the table's creations", &1, &held).within(table));
        }
    }
    let column = format!("\"{SECRET}\"");
    if !of_table(&held, "CREATE TABLE", "kind_1").iter().all(|made| made.contains(&format!("{column} text"))) {
        return Err(Failure::missing("text column of the sensitive fact in the current table", &held).within(&column));
    }
    let (unit_text, first, second) = (quoted(&unit.to_string()), quoted(FIRST), quoted(SECOND));
    let current = of_table(&held, "INSERT", "kind_1").join(";\n");
    if !current.contains(&unit_text) || !current.contains(&second) || current.contains(&first) {
        return Err(Failure::unequal("the unit's current row, its last value opened and no earlier one", &(&unit_text, &second), &current));
    }
    let history = of_table(&held, "INSERT", "kind_1_history").join(";\n");
    if !history.contains(&unit_text) || !history.contains(&first) || !history.contains(&second) {
        return Err(Failure::unequal("the unit's history, both versions with their values", &(&unit_text, &first, &second), &history));
    }
    Ok(())
}

/// The portal's key reads a product's wall, but no sensitive value of it opened: its dump holds the sealed bytes in a bytea column
/// and neither value's plaintext; the wall's own key is given the value opened.
#[test]
fn private_a_sensitive_value_is_plaintext_only_under_the_walls_own_key() -> Result<(), Failure> {
    let server = Server::start()?;
    let (own, unit) = product(&server)?;
    let download = String::from(text_of(&own.export(&server)?.given("the export")?, "download")?);
    let portal = server.portal_on(own.place.wall())?;
    let held = statements(&portal.dump(&server, &download)?.given("the dump by the portal's key")?)?;
    let joined = held.join(";\n");
    for plain in [FIRST, SECOND] {
        let pairs: Vec<String> = plain.as_bytes().iter().map(|byte| format!("{byte:02X}")).collect();
        let hex = pairs.concat();
        if joined.contains(plain) || joined.contains(&hex) {
            return Err(Failure::standing("a plaintext the portal's dump holds", &[plain]));
        }
    }
    let column = format!("\"{SECRET}\"");
    if !of_table(&held, "CREATE TABLE", "kind_1").iter().all(|made| made.contains(&format!("{column} bytea"))) {
        return Err(Failure::missing("bytea column of the sensitive fact in the portal's current table", &held).within(&column));
    }
    let current = of_table(&held, "INSERT", "kind_1").join(";\n");
    if !current.contains(&quoted(&unit.to_string())) || !current.contains("'\\x") {
        return Err(Failure::missing("sealed bytes in the unit's current row for the portal", &current).within(&unit));
    }
    let opened = statements(&own.dump(&server, &download)?.given("the dump by the wall's key")?)?.join(";\n");
    if !opened.contains(&quoted(SECOND)) {
        return Err(Failure::missing("opened value in the dump of the wall's own key", &opened));
    }
    Ok(())
}

/// The export and the dump write nothing: the wall's last act is the same before and after, so the same address answers the same
/// statements; the product's folder holds no file but the usage ledger's; and an address past the wall's last act is refused.
#[test]
fn immutable_the_export_writes_no_act_and_no_file() -> Result<(), Failure> {
    let server = Server::start()?;
    let (own, _unit) = product(&server)?;
    let first = own.export(&server)?.given("the first export")?;
    let download = String::from(text_of(&first, "download")?);
    let once = statements(&own.dump(&server, &download)?.given("the first dump")?)?;
    let again = own.export(&server)?.given("the second export")?;
    if text_of(&again, "download")? != download {
        return Err(Failure::unequal("the address of the second export", &download, &again));
    }
    let twice = statements(&own.dump(&server, &download)?.given("the second dump")?)?;
    if once != twice {
        return Err(Failure::unequal("the statements of the second dump at the same address", &once, &twice));
    }
    let usage = server.folder.join("usage");
    let files = server.files()?;
    if let Some(kept) = files.iter().find(|file| !file.starts_with(&usage)) {
        return Err(Failure::standing("a file in the product's folder that is not the usage ledger's", &[kept]).within(&files));
    }
    let through: i64 = download.rsplit('/').next().ok_or_else(|| Failure::missing("number", &download))?.parse()?;
    let past = format!("/v1/walls/{}/exports/{}", own.place.wall(), through.checked_add(1).ok_or_else(|| Failure::overflow("the number past the last act"))?);
    let refused = own.dump(&server, &past)?;
    if refused.status != 404 || refused.body.get("code").and_then(Value::as_str) != Some(HEAD_UNKNOWN) {
        return Err(Failure::unequal("the refusal of a dump past the last act", &(404, HEAD_UNKNOWN), &refused));
    }
    Ok(())
}
