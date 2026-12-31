//! A wall under its product (contract 28; gap 1): a request of `/v1/products/{product}/walls/{wall}/...` is served only when its
//! `x-sreg-product` header names the path's product and the platform wall states the wall of it, each other case refused with a code of its
//! own; the paths of contract 27 are served beside it; the wall's usage counts the requests of both; and docs/contract.json is the front's
//! own answer. A front in this process on databases of its own. Tests use no assert macro (clippy.toml): each returns
//! `Result<(), Failure>`.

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
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) { Ok(()) } else { Err(Failure::unequal("the refusal", &(status, code), self).within(what)) }
    }

    /// The text at `path` in the reply.
    fn text(&self, path: &str) -> Result<&str, Failure> {
        self.body.pointer(path).and_then(Value::as_str).ok_or_else(|| Failure::missing("text at this path", self).within(path))
    }

    /// The meter `name` must be measured with the value `value`.
    fn measures(&self, name: &str, value: u64) -> Result<(), Failure> {
        let meter = self.body.get(name).ok_or_else(|| Failure::missing("meter of this name", self).within(name))?;
        if meter.get("status").and_then(Value::as_str) == Some("measured") && meter.get("value").and_then(Value::as_u64) == Some(value) { Ok(()) } else { Err(Failure::unequal("the meter's status and value", &("measured", value), meter).within(name)) }
    }
}

/// A front over databases of its own, a product on it whose project wall the front founded, and the product's sandbox key there.
struct Scene {
    front: Front,
    product: Uuid,
    wall: Uuid,
    agent: Uuid,
    secret: Secret,
    _databases: [Database; 3],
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
        let (front, portal, databases) = started().await?;
        let portal = Portal::of(&sent(&front, "GET", "/v1/platform", &[], &Value::Null).await?.body, &portal)?;
        let (developer, organization, product) = (id::issue(), id::issue(), id::issue());
        let mut answers = Vec::new();
        for (path, body) in [
            ("/v1/platform/developer", json!({"account": "dev@example.test", "organization": "Notes Inc", "carried": {"developer": developer.to_string(), "organization": organization.to_string()}})),
            ("/v1/walls", json!({"environment": "live"})),
        ] {
            answers.push(sent(&front, "POST", path, &[("jowgik-proof", portal.proof("POST", path, Some(&body))?.to_string())], &body).await?.ok(path)?);
        }
        let issued = answers.get(1).ok_or_else(|| Failure::missing("wall issued", &answers))?.text("/wall")?.to_owned();
        let body = json!({"developer": developer.to_string(), "organization": organization.to_string(), "name": "Notes", "product": product.to_string(), "project": {"wall": issued}});
        let _made = sent(&front, "POST", "/v1/platform/products", &[("jowgik-proof", portal.proof("POST", "/v1/platform/products", Some(&body))?.to_string())], &body).await?.ok("the product")?;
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
        Ok(Self { front, product, wall: secret.wall(), agent, secret, _databases: databases })
    }

    /// The wall's usage read at `path` by its key, the product header naming `named` when one is given.
    async fn usage(&self, path: &str, named: Option<Uuid>) -> Result<Reply, Failure> {
        let proof = signed(&self.secret, self.wall, self.agent, Asked::Usage.hash(self.wall)?)?;
        let mut headers = vec![("jowgik-proof", proof)];
        headers.extend(named.map(|product| (PRODUCT, product.to_string())));
        sent(&self.front, "GET", path, &headers, &Value::Null).await
    }
}

/// The proof of `hash` by the key `secret` as `agent` on `wall`, as the header carries it.
fn signed(secret: &Secret, wall: Uuid, agent: Uuid, hash: [u8; 32]) -> Result<String, Failure> {
    let (key, place, claim) = (secret.signing(agent)?, Place::new(wall, KeyIds::new(secret.origin(), secret.key(), agent), id::issue()), id::issue());
    let received = Claim::new(&key, |named| place.named(claim, &named), hash, Custom::Absent)?.sign(&key)?;
    Ok(ProofBody::shown(&received).to_string())
}

#[test]
fn enforced_a_wall_is_served_under_its_own_product_alone() -> Result<(), Failure> {
    run(async {
        let scene = Scene::made().await?;
        let another = id::issue();
        let own = format!("/v1/products/{}/walls/{}/usage", scene.product, scene.wall);
        let foreign = format!("/v1/products/{another}/walls/{}/usage", scene.wall);
        let _served = scene.usage(&own, Some(scene.product)).await?.ok("the wall under its product")?;
        scene.usage(&own, None).await?.refused(400, "JG1637", "no product header")?;
        scene.usage(&own, Some(another)).await?.refused(400, "JG1638", "a header of another product")?;
        scene.usage(&foreign, Some(another)).await?.refused(409, "JG1639", "the wall under another product")?;
        // A stranger, with no proof, is not told whose the wall is.
        sent(&scene.front, "GET", &foreign, &[(PRODUCT, another.to_string())], &Value::Null).await?.refused(400, "JG1513", "another product's path with no proof")?;
        Ok(())
    })
}

#[test]
fn compatible_contract_27s_path_is_served_and_the_usage_counts_both_paths() -> Result<(), Failure> {
    run(async {
        let scene = Scene::made().await?;
        let (own, old) = (format!("/v1/products/{}/walls/{}/usage", scene.product, scene.wall), format!("/v1/walls/{}/usage", scene.wall));
        let _first = scene.usage(&old, None).await?.ok("the wall by contract 27's path")?;
        let _second = scene.usage(&own, Some(scene.product)).await?.ok("the wall under its product")?;
        scene.usage(&format!("/v1/products/{}/walls/{}/usage", id::issue(), scene.wall), None).await?.refused(400, "JG1637", "a request refused before its proof")?;
        // Counted so far: the two reads, and the key's place among the requests its proof held for.
        let third = scene.usage(&own, Some(scene.product)).await?.ok("the third read")?;
        third.measures("reads", 2)?;
        third.measures("requests", 3)?;
        third.measures("clientErrors", 0)?;
        match third.body.pointer("/awakeSeconds/status").and_then(Value::as_str) {
            Some("unknown") => Ok(()),
            other => Err(Failure::unequal("the status of the awake seconds of a front with no host", &Some("unknown"), &other)),
        }
    })
}

#[test]
fn ssot_the_committed_contract_is_the_fronts_own_answer() -> Result<(), Failure> {
    run(async {
        let (front, _portal, _databases) = started().await?;
        let answered = sent(&front, "GET", "/v1/contract", &[], &Value::Null).await?.ok("the contract")?.body;
        let committed: Value = serde_json::from_str(include_str!("../../../docs/contract.json"))?;
        if answered == committed { Ok(()) } else { Err(Failure::unequal("docs/contract.json, which must be the front's answer", &answered, &committed)) }
    })
}
