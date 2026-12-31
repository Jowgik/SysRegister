//! `sreg deploy` against the front over real HTTP (ADR 0021, point 4): a product is made through the portal's routes, as the console
//! makes one, and the secret key its creation shows deploys a definitions file to the product's sandbox: refused while the sandbox is not
//! founded, then declared in the project, waiting for the sealer (which the test is) and, run again, moved. The front's binary is started
//! by the test on databases of its own, as crates/cli/tests/deploy.rs starts it. Tests use no assert macro (clippy.toml): each returns
//! `Result<(), Failure>`.

use base::id::{self, Uuid};
use engine::keys::{KeyService, KeyStore};
use engine::walls::{Anchor, Walls};
use engine::writer::Clock;
use sealer::s3::{S3Heads, Trust};
use sealer::signing::Outcome;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use support::database::Database;
use support::failure::{Failure, same};
use support::project::{Portal, key_order};

/// The front's binary, built by the workspace's own cargo: a test of another package is not given its path.
fn front_binary() -> Result<PathBuf, Failure> {
    let status = Command::new(env!("CARGO")).args(["build", "--locked", "-p", "front", "--bin", "sreg-front"]).current_dir(env!("CARGO_MANIFEST_DIR")).status()?;
    if !status.success() {
        return Err(Failure::missing("built binary of the front", &status));
    }
    let own = Path::new(env!("CARGO_BIN_EXE_sreg"));
    Ok(own.parent().ok_or_else(|| Failure::missing("folder of the sreg binary", own))?.join("sreg-front"))
}

fn text(value: &Value, field: &str) -> Result<String, Failure> {
    value.get(field).and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing("text", value).within(field))
}

/// The front's binary on three databases, with a head store the test is the sealer of; killed, then its databases dropped and its folder
/// removed, at the end.
struct Server {
    child: Child,
    url: String,
    folder: PathBuf,
    _sandbox: Database,
    live: Database,
    keys: Database,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _killed = self.child.kill();
        let _waited = self.child.wait();
        let _removed = std::fs::remove_dir_all(&self.folder);
    }
}

impl Server {
    fn start() -> Result<Self, Failure> {
        let (sandbox, live, keys) = (Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?);
        let folder = std::env::temp_dir().join(format!("sreg-front-{}", id::issue()));
        std::fs::create_dir(&folder).map_err(|why| Failure::file(&folder, why))?;
        let sealer_key = folder.join("sealer.key");
        let environment = support::head_store(&sealer_key)?;
        std::fs::write(&sealer_key, support::project::sealer().key().to_bytes()).map_err(|why| Failure::file(&sealer_key, why))?;
        let portal = folder.join("portal.key");
        let portal_text = portal.to_str().ok_or_else(|| Failure::missing("text in a file's path", &portal))?;
        let made = Command::new(env!("CARGO_BIN_EXE_sreg")).args(["operator", "keys", "new", "--out", portal_text]).output()?;
        let made: Value = serde_json::from_slice(&made.stdout)?;
        let mut child = Command::new(front_binary()?)
            .envs(environment)
            .env("SREG_FRONT_ADDRESS", "127.0.0.1:0")
            .env("SREG_SANDBOX_URL", sandbox.url())
            .env("SREG_LIVE_URL", live.url())
            .env("SREG_KEYS_URL", keys.url())
            .env("SREG_PORTAL_KEY", text(&made, "public")?)
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let stdout = child.stdout.take().ok_or_else(|| Failure::missing("stdout", &child))?;
        let mut printed = String::new();
        let _read = BufReader::new(stdout).read_line(&mut printed)?;
        let address = printed.trim().strip_prefix("listening ").ok_or_else(|| Failure::missing("address the front listens on", &printed))?;
        let url = format!("http://{address}");
        Ok(Self { child, url, folder, _sandbox: sandbox, live, keys })
    }

    /// A platform request signed by the portal, which must be answered 200: its body.
    fn platform(&self, path: &str, body: &Value) -> Result<Value, Failure> {
        let front = cli::http::Front::at(&self.url).map_err(|refused| Failure::missing("front", &refused))?;
        let sent = |method: &str, path: &str, proof: Option<&Value>, body: Option<&Value>| front.send(method, path, proof, body).map_err(|refused| Failure::missing("reply of the front", &refused).within(path));
        let portal = Portal::of_file(sent("GET", "/v1/platform", None, None)?.body(), &self.folder.join("portal.key"))?;
        let reply = sent("POST", path, Some(&portal.proof("POST", path, Some(body))?), Some(body))?;
        if reply.status() == 200 { Ok(reply.into_body()) } else { Err(Failure::unequal("the status", &200, &reply).within(path)) }
    }

    /// The chain of `wall` in the live database signed by the sealer this test is, as the separate sealer signs it (design.md E5).
    fn seal(&self, wall: &str) -> Result<usize, Failure> {
        let wall: Uuid = id::parse(wall)?;
        support::project::run(async {
            let sealer = support::project::sealer();
            let bucket = std::env::var("HEAD_STORE_BUCKET").map_err(|why| Failure::variable("HEAD_STORE_BUCKET", why))?;
            let trust = Trust::from_env().map_err(|why| Failure::missing("trust of the head store", &why))?;
            let mut store = S3Heads::connect(sealer.key(), bucket.clone(), 1, &trust).await?;
            let reader = S3Heads::connect(sealer.key(), bucket, 1, &trust).await?;
            let service: Arc<dyn KeyService> = Arc::new(KeyStore::connect(self.keys.url(), 2).await?);
            let walls = Walls::connect(self.live.url(), 2, service, Anchor::new(Arc::new(reader), sealer.key())).await?;
            let reopened = walls.reopen_all(&Clock::System).await?;
            let opened = reopened.iter().find(|each| each.wall() == wall).ok_or_else(|| Failure::missing("wall among the walls the database founded", &wall))?;
            let chain = walls.stored_chain(opened.writer().map_err(Clone::clone)?).await?;
            match sealer.seal_log(chain, &mut store).await? {
                Outcome::Signed(written) => Ok(written),
                Outcome::Withheld(report) => Err(Failure::missing("signature of the chain", &report).within(&wall)),
            }
        })
    }

    /// `sreg deploy` of `file` by `secret`: whether it exited 0, and the JSON of the stream it told its end on.
    fn deploys(&self, file: &Path, secret: &str) -> Result<(bool, Value), Failure> {
        let output = Command::new(env!("CARGO_BIN_EXE_sreg")).arg("deploy").arg(file).env("SREG_SECRET_KEY", secret).env("SREG_URL", &self.url).stdin(Stdio::null()).output()?;
        let told = if output.status.success() { &output.stdout } else { &output.stderr };
        let shown = std::str::from_utf8(told)?;
        Ok((output.status.success(), serde_json::from_str(shown).map_err(|why| Failure::from(why).within(shown))?))
    }
}

/// The definitions file of one entity kind.
fn notes() -> Value {
    let text = |only: &Value| json!({"type": "text", "shortest": 1_i64, "longest": 40_i64, "format": ["letter", "space"], "choices": only});
    json!({"kinds": [{
        "name": "Note", "atom": "entity", "access": "open", "state": "status", "first": "draft",
        "steps": [{"from": "draft", "to": "published"}, {"from": "published", "to": "draft"}],
        "facts": [
            {"name": "status", "sensitive": false, "required": true, "limits": text(&json!({"only": ["draft", "published"]}))},
            {"name": "title", "sensitive": false, "required": true, "limits": text(&json!("any"))},
        ],
    }]})
}

/// What a deploy that exited 0 says, each part named.
#[derive(Debug, PartialEq)]
struct Told {
    /// Whether the deploy has nothing left to do.
    done: Option<bool>,
    /// How many acts it applied.
    applied: Option<usize>,
    /// The kinds it waits for the sealer on.
    sealing: Option<Value>,
}

/// What a deploy that exited 0 says: whether it is done, how many acts it applied, and the kinds it waits for.
fn told(ran: &(bool, Value)) -> Result<Told, Failure> {
    let (true, answer) = ran else { return Err(Failure::missing("success of the deploy", ran)) };
    Ok(Told {
        done: answer.get("done").and_then(Value::as_bool),
        applied: answer.get("applied").and_then(Value::as_array).map(Vec::len),
        sealing: answer.get("sealing").cloned(),
    })
}

/// A product's own sandbox key deploys to its sandbox by the product's path: the front holds the path to the header and the wall to the
/// product (`Front::entered`), so a deploy by another path or header would be refused. Before the sandbox is founded there is nothing to
/// move; then the deploy declares, waits for the sealer, moves, and has nothing left to do.
#[test]
fn connected_a_products_key_deploys_a_file_to_its_sandbox() -> Result<(), Failure> {
    let server = Server::start()?;
    let started = server.platform("/v1/platform/developer", &json!({"account": "dev@example.test", "organization": "Notes Inc"}))?;
    let (developer, organization) = (text(&started, "developer")?, text(&started, "organization")?);
    let project = text(&server.platform("/v1/walls", &json!({"environment": "live"}))?, "wall")?;
    let made = server.platform("/v1/platform/products", &json!({"developer": developer, "organization": organization, "name": "Notes", "project": {"wall": project}}))?;
    let product = text(&made, "product")?;
    let sandbox_key = server.platform(&format!("/v1/platform/products/{product}/keys"), &key_order(&developer, "sandbox", "deploy"))?;
    let secret = text(&sandbox_key, "secret").map_err(|_shows_the_key| Failure::missing("secret of the sandbox key", &product))?;
    let file = server.folder.join("sreg.definitions.json");
    std::fs::write(&file, notes().to_string()).map_err(|why| Failure::file(&file, why))?;

    let (done, unfounded) = server.deploys(&file, &secret)?;
    same("a deploy before the sandbox is founded", &(done, text(&unfounded, "code")?.as_str()), &(false, "JG1605"))?;

    let _signed = server.seal(&project)?;
    let sandbox = text(&server.platform("/v1/walls", &json!({"environment": "sandbox"}))?, "wall")?;
    let _joined = server.platform(&format!("/v1/platform/products/{product}/members"), &json!({"developer": developer, "sandbox": {"wall": sandbox}}))?;

    same("the first deploy", &told(&server.deploys(&file, &secret)?)?, &Told { done: Some(false), applied: Some(3), sealing: Some(json!(["Note"])) })?;
    let _signed = server.seal(&project)?;
    same("the deploy run again", &told(&server.deploys(&file, &secret)?)?, &Told { done: Some(true), applied: Some(1), sealing: Some(json!([])) })?;
    same("a deploy of what stands", &told(&server.deploys(&file, &secret)?)?, &Told { done: Some(true), applied: Some(0), sealing: Some(json!([])) })
}
