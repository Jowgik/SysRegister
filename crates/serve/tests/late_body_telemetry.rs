//! A request whose body did not come within the read deadline is refused JG1599 and counted in the telemetry of the wall its path
//! names when the front holds it (defects.md row 133): under its product when the product header matches the path's product (contract
//! 28), by its path alone (contract 27), and under no wall when it names no held wall of its product. A front in this process on
//! databases of its own. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use base::id::{self, Uuid};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use contract::place::{KeyIds, Place};
use contract::wire::{Asked, ProofBody};
use engine::walls::Anchor;
use hyper::Request;
use serde_json::{Value, json};
use serve::keys::Secret;
use serve::{Front, Settings};
use std::sync::Arc;
use support::database::Database;
use support::failure::Failure;
use support::project::{Portal, key_order, run, sealer};
use trigger::claim::{Claim, Custom};
use trigger::key::OriginKey;

/// The header a request names its product in.
const PRODUCT: &str = "x-sreg-product";

/// The route of an act under its product and of an act by the wall alone.
const ACT_UNDER_PRODUCT: &str = "POST /v1/products/{product}/walls/{wall}/acts";
const ACT_ALONE: &str = "POST /v1/walls/{wall}/acts";

/// One reply: its status and its JSON.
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
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) {
            Ok(())
        } else {
            Err(Failure::unequal("the refusal", &(status, code), self).within(what))
        }
    }

    /// The text at `path` in the reply.
    fn text(&self, path: &str) -> Result<&str, Failure> {
        self.body.pointer(path).and_then(Value::as_str).ok_or_else(|| Failure::missing("text at this path", self).within(path))
    }
}

/// A front over databases of its own, a product on it whose project wall the front founded, and the product's sandbox key there.
struct Scene {
    front: Front,
    portal: Portal,
    product: Uuid,
    wall: Uuid,
    agent: Uuid,
    secret: Secret,
    databases: [Database; 3],
}

/// One request answered by the front, through the door its listener uses.
async fn sent(front: &Front, method: &str, path: &str, headers: &[(&str, String)], body: &Value) -> Result<Reply, Failure> {
    let mut request = Request::builder().method(method).uri(path);
    for (name, value) in headers {
        request = request.header(*name, value);
    }
    let text = if body.is_null() { String::new() } else { body.to_string() };
    let answer = front.answer_read(request.body(Ok(text.into_bytes())).map_err(|why| Failure::standing("a request that could not be made", &[why]))?).await;
    Ok(Reply { status: answer.status().as_u16(), body: serde_json::from_str(answer.body()).map_err(|why| Failure::from(why).within(answer.body()))? })
}

/// The front of a test, with its databases and the portal's secret.
async fn started() -> Result<(Front, Vec<u8>, [Database; 3]), Failure> {
    let databases = [Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?];
    let [sandbox, live, keys] = &databases;
    let portal: Vec<u8> = id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect();
    let public = STANDARD.encode(OriginKey::public_of(&portal)?);
    let settings = Settings::new(String::from("127.0.0.1:0"), sandbox.url().to_owned(), live.url().to_owned(), public, keys.url().to_owned());
    let anchor = Anchor::new(Arc::new(::sealer::store::MemoryHeads::signed_by(sealer().key())), sealer().key());
    let front = Front::start(&settings, anchor).await?;
    Ok((front, portal, databases))
}

impl Scene {
    async fn made() -> Result<Self, Failure> {
        let (front, portal_secret, databases) = started().await?;
        let portal = Portal::of(&sent(&front, "GET", "/v1/platform", &[], &Value::Null).await?.body, &portal_secret)?;
        let (developer, organization, product) = (id::issue(), id::issue(), id::issue());
        let mut answers = Vec::new();
        for (path, body) in [
            ("/v1/platform/developer", json!({"account": "dev@example.test", "organization": "Notes Inc", "carried": {"developer": developer.to_string(), "organization": organization.to_string()}})),
            ("/v1/walls", json!({"environment": "live"})),
        ] {
            let proof = portal.proof("POST", path, Some(&body))?.to_string();
            answers.push(sent(&front, "POST", path, &[("jowgik-proof", proof)], &body).await?.ok(path)?);
        }
        let issued = answers.get(1).ok_or_else(|| Failure::missing("wall issued", &answers))?.text("/wall")?.to_owned();
        let body = json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "Notes", "product": product.to_string(), "project": {"wall": issued}});
        let proof = portal.proof("POST", "/v1/platform/products", Some(&body))?.to_string();
        let _made = sent(&front, "POST", "/v1/platform/products", &[("jowgik-proof", proof)], &body).await?.ok("the product")?;
        let path = format!("/v1/platform/products/{product}/keys");
        let order = key_order(&developer, "sandbox", "read-write");
        let key = sent(&front, "POST", &path, &[("jowgik-proof", portal.proof("POST", &path, Some(&order))?.to_string())], &order).await?.ok("the key ordered")?;
        let secret = Secret::parse(key.text("/secret")?)?;

        let asked = signed(&secret, secret.wall(), secret.key(), Asked::Place.hash(secret.key())?)?;
        let place = sent(&front, "GET", &format!("/v1/keys/{}/place", secret.key()), &[("jowgik-proof", asked)], &Value::Null).await?.ok("the key's place")?;
        if place.text("/product")? != product.to_string() {
            return Err(Failure::unequal("the product of the key's place", &product, &place));
        }
        let agent = id::parse(place.text("/project/agent")?)?;
        Ok(Self { front, portal, product, wall: secret.wall(), agent, secret, databases })
    }

    /// The wall's telemetry read at `path` by its key, the product header naming `named` when one is given.
    async fn telemetry(&self, path: &str, named: Option<Uuid>) -> Result<Reply, Failure> {
        let proof = signed(&self.secret, self.wall, self.agent, Asked::Telemetry.request(self.wall, "GET", path, &[])?)?;
        let mut headers = vec![("jowgik-proof", proof)];
        if let Some(product) = named {
            headers.push((PRODUCT, product.to_string()));
        }
        sent(&self.front, "GET", path, &headers, &Value::Null).await
    }

    /// The platform's telemetry read on the portal's proof.
    async fn platform_telemetry(&self) -> Result<Reply, Failure> {
        let proof = self.portal.proof("GET", "/v1/platform/telemetry", None)?.to_string();
        sent(&self.front, "GET", "/v1/platform/telemetry", &[("jowgik-proof", proof)], &Value::Null).await
    }

    /// A request whose body did not come within the read deadline: its head only, as the listener hands it to `Front::answer_late`.
    async fn late(&self, method: &str, path: &str, named: Option<Uuid>) -> Result<Reply, Failure> {
        let mut builder = Request::builder().method(method).uri(path);
        if let Some(product) = named {
            builder = builder.header(PRODUCT, product.to_string());
        }
        let built = builder.body(()).map_err(|why| Failure::standing("a request that could not be made", &[why]))?;
        let (head, ()) = built.into_parts();
        let answer = self.front.answer_late(head).await;
        Ok(Reply { status: answer.status().as_u16(), body: serde_json::from_str(answer.body()).map_err(|why| Failure::from(why).within(answer.body()))? })
    }
}

/// The proof of `hash` by the key `secret` as `agent` on `wall`, as the header carries it.
fn signed(secret: &Secret, wall: Uuid, agent: Uuid, hash: [u8; 32]) -> Result<String, Failure> {
    let (key, place, claim) = (secret.signing(agent)?, Place::new(wall, KeyIds::new(secret.origin(), secret.key(), agent), id::issue()), id::issue());
    let received = Claim::new(&key, |named| place.named(claim, &named), hash, Custom::Absent)?.sign(&key)?;
    Ok(ProofBody::shown(&received).to_string())
}

/// The wall `wall` in a telemetry answer.
fn shown_wall(read: &Reply, wall: Uuid) -> Result<&Value, Failure> {
    let named = wall.to_string();
    let walls = read.body.get("walls").and_then(Value::as_array).ok_or_else(|| Failure::missing("walls", read))?;
    for each in walls {
        if each.get("wall").and_then(Value::as_str) == Some(named.as_str()) {
            return Ok(each);
        }
    }
    Err(Failure::missing("the wall's telemetry", read))
}

/// The requests no proof proved in a platform telemetry answer.
fn no_wall(read: &Reply) -> Result<&Value, Failure> {
    let walls = read.body.get("walls").and_then(Value::as_array).ok_or_else(|| Failure::missing("walls", read))?;
    for each in walls {
        if let Some(Value::Null) = each.get("wall") {
            return Ok(each);
        }
    }
    Err(Failure::missing("the requests no proof proved", read))
}

/// The route `name` in a wall's telemetry.
fn route<'a>(shown: &'a Value, name: &str) -> Result<Option<&'a Value>, Failure> {
    let routes = shown.get("routes").and_then(Value::as_array).ok_or_else(|| Failure::missing("routes", shown))?;
    for each in routes {
        if each.get("route").and_then(Value::as_str) == Some(name) {
            return Ok(Some(each));
        }
    }
    Ok(None)
}

/// The route no route has in a wall's telemetry.
fn no_route(shown: &Value) -> Result<Option<&Value>, Failure> {
    let routes = shown.get("routes").and_then(Value::as_array).ok_or_else(|| Failure::missing("routes", shown))?;
    for each in routes {
        if let Some(Value::Null) = each.get("route") {
            return Ok(Some(each));
        }
    }
    Ok(None)
}

/// The whole number `field` of `value`.
fn number(value: &Value, field: &str) -> Result<i64, Failure> {
    value.get(field).and_then(Value::as_i64).ok_or_else(|| Failure::missing("number", value).within(field))
}

/// The route must count `timeouts` timeouts and `requests` requests.
fn counted(route: &Value, timeouts: i64, requests: i64, what: &str) -> Result<(), Failure> {
    let got = (number(route, "timeouts")?, number(route, "requests")?);
    if got == (timeouts, requests) {
        Ok(())
    } else {
        Err(Failure::unequal("the route's timeouts and requests", &(timeouts, requests), &got).within(what))
    }
}

/// A late body on a wall under its product, with the matching product header, is a timeout of its route on that wall.
#[test]
fn correct_a_late_body_under_a_product_wall_path_counts_on_its_wall() -> Result<(), Failure> {
    run(async {
        let scene = Scene::made().await?;
        let acts = format!("/v1/products/{}/walls/{}/acts", scene.product, scene.wall);
        scene.late("POST", &acts, Some(scene.product)).await?.refused(408, "JG1599", "the late body")?;
        let path = format!("/v1/products/{}/walls/{}/telemetry", scene.product, scene.wall);
        let read = scene.telemetry(&path, Some(scene.product)).await?.ok("the wall's telemetry")?;
        let shown = shown_wall(&read, scene.wall)?;
        let entry = route(shown, ACT_UNDER_PRODUCT)?.ok_or_else(|| Failure::missing(ACT_UNDER_PRODUCT, shown))?;
        counted(entry, 1, 1, "the route of the late body")
    })
}

/// A late body on the wall's own deprecated path is a timeout of its route on that wall.
#[test]
fn correct_a_late_body_under_the_wall_alone_counts_on_its_wall() -> Result<(), Failure> {
    run(async {
        let scene = Scene::made().await?;
        let acts = format!("/v1/walls/{}/acts", scene.wall);
        scene.late("POST", &acts, None).await?.refused(408, "JG1599", "the late body")?;
        let path = format!("/v1/walls/{}/telemetry", scene.wall);
        let read = scene.telemetry(&path, None).await?.ok("the wall's telemetry")?;
        let shown = shown_wall(&read, scene.wall)?;
        let entry = route(shown, ACT_ALONE)?.ok_or_else(|| Failure::missing(ACT_ALONE, shown))?;
        counted(entry, 1, 1, "the route of the late body")
    })
}

/// A late body naming no held wall of the path's product is counted under no wall, on the platform alone: a product header that is
/// missing or of another product, a wall the front holds not, a wall of another product, and a route that names no wall.
#[test]
fn enforced_a_late_body_with_no_held_wall_of_its_product_counts_only_for_the_platform() -> Result<(), Failure> {
    run(async {
        let scene = Scene::made().await?;
        let other = id::issue();
        let against_product = format!("/v1/products/{}/walls/{}/acts", scene.product, scene.wall);
        scene.late("POST", &against_product, None).await?.refused(408, "JG1599", "a late body with no product header")?;
        let under_other = format!("/v1/products/{other}/walls/{}/acts", scene.wall);
        scene.late("POST", &under_other, Some(other)).await?.refused(408, "JG1599", "a late body under another product")?;
        let unknown = id::issue();
        let unknown_acts = format!("/v1/walls/{unknown}/acts");
        scene.late("POST", &unknown_acts, None).await?.refused(408, "JG1599", "a late body to a wall the front holds not")?;
        scene.late("GET", "/v1/contract", None).await?.refused(408, "JG1599", "a late body on a route naming no wall")?;

        let path = format!("/v1/walls/{}/telemetry", scene.wall);
        let read = scene.telemetry(&path, None).await?.ok("the wall's telemetry")?;
        let shown = shown_wall(&read, scene.wall)?;
        let wall_routes = shown.get("routes").and_then(Value::as_array).ok_or_else(|| Failure::missing("routes", shown))?;
        for each in wall_routes {
            if number(each, "timeouts")? != 0 {
                return Err(Failure::unequal("the timeouts on the held wall's routes", &0, &number(each, "timeouts")?));
            }
        }

        let platform = scene.platform_telemetry().await?.ok("the platform's telemetry")?;
        let shown = no_wall(&platform)?;
        let under_product = route(shown, ACT_UNDER_PRODUCT)?.ok_or_else(|| Failure::missing(ACT_UNDER_PRODUCT, shown))?;
        counted(under_product, 2, 2, "the late bodies under a product that named no held wall of it")?;
        let alone = route(shown, ACT_ALONE)?.ok_or_else(|| Failure::missing(ACT_ALONE, shown))?;
        counted(alone, 1, 1, "the late body to a wall the front holds not")?;
        let platform_route = route(shown, "GET /v1/contract")?.ok_or_else(|| Failure::missing("GET /v1/contract", shown))?;
        counted(platform_route, 1, 1, "the late body on a route naming no wall")?;
        if no_route(shown)?.is_some() {
            return Err(Failure::missing("no route-less late body counted", shown));
        }
        Ok(())
    })
}

/// Connections the product's gate ended at a deadline, counted in the product's usage rows, are timeouts of the route no route has on
/// each of the product's walls: the product's rows of the wall's environment count, another product's and another wall's do not.
#[test]
fn correct_the_gates_deadline_timeouts_are_counted_on_the_walls_telemetry() -> Result<(), Failure> {
    run(async {
        use contract::usage::Entry;
        use contract::wire::Environment;
        use serve::usage_store::{self, Counting, UsageRecord};
        use std::time::{SystemTime, UNIX_EPOCH};

        let scene = Scene::made().await?;
        let now = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)?.as_micros())?;
        let [_sandbox, live, _keys] = &scene.databases;
        let rows = usage_store::store(engine::kept::connect(live.url(), 1).await?).await?;
        let another_product = id::issue();
        let another_wall = id::issue();
        let records = [
            UsageRecord::new(scene.product, Counting::Product, Environment::Live, now, Entry::GateTimeouts(1)),
            UsageRecord::new(scene.product, Counting::Product, Environment::Live, now, Entry::GateTimeouts(1)),
            UsageRecord::new(another_product, Counting::Product, Environment::Live, now, Entry::GateTimeouts(1)),
            UsageRecord::new_routed(
                scene.product,
                Counting::Wall(scene.wall),
                Environment::Live,
                now,
                Entry::GateTimeouts(1),
                Some(String::from(ACT_UNDER_PRODUCT)),
            ),
            UsageRecord::new(scene.product, Counting::Wall(another_wall), Environment::Live, now, Entry::GateTimeouts(1)),
        ];
        for record in &records {
            usage_store::record(&rows, record).await?;
        }

        let path = format!("/v1/walls/{}/telemetry", scene.wall);
        let read = scene.telemetry(&path, None).await?.ok("the wall's telemetry")?;
        let shown = shown_wall(&read, scene.wall)?;
        let entry = no_route(shown)?.ok_or_else(|| Failure::missing("the route no route has", shown))?;
        counted(entry, 2, 0, "the gate timeouts on the wall's telemetry")?;
        let entry = route(shown, ACT_UNDER_PRODUCT)?.ok_or_else(|| Failure::missing(ACT_UNDER_PRODUCT, shown))?;
        counted(entry, 1, 0, "the routed gate timeout on the wall's telemetry")?;

        let platform = scene.platform_telemetry().await?.ok("the platform's telemetry")?;
        let shown = shown_wall(&platform, scene.wall)?;
        let entry = no_route(shown)?.ok_or_else(|| Failure::missing("the route no route has", shown))?;
        counted(entry, 2, 0, "the gate timeouts on the platform's telemetry")?;
        let entry = route(shown, ACT_UNDER_PRODUCT)?.ok_or_else(|| Failure::missing(ACT_UNDER_PRODUCT, shown))?;
        counted(entry, 1, 0, "the routed gate timeout on the platform's telemetry")?;
        Ok(())
    })
}
