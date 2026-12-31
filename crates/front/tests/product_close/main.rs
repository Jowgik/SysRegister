//! A product's delete over real HTTP (ADR 0011; founder, 2026-12-15: "ok. accepted", "ended.", "A."): the owner of the product's
//! organization closes it, every key of its walls ends and answers JG409, and nothing is added to it after; a developer who is not the
//! owner is refused; a product with a wall the developer founded with their own key is refused before any act, and stands as it stood; a
//! delete sent again answers the same. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

mod harness;

use crate::harness::{Reply, Server, Signing, Where, place_read, secret};
use support::failure::Failure;
use support::project::key_order;
use base::id::{self, Uuid};
use contract::founding::Founder;
use contract::place::{KeyIds, Place};
use contract::state::STATE;
use contract::wire::{Environment, base64};
use engine::command::Command;
use serde_json::{Value, json};
use trigger::key::OriginKey;

/// The trigger unit's code of a key that ended.
const KEY_ENDED: &str = "JG409";

/// The front's code of a product that holds no key the front made.
const KEYS_UNHELD: &str = "JG1539";

/// The front's code of a developer who is not the owner of the product's organization.
const NOT_OWNED: &str = "JG1576";

/// The front's code of a product closing or closed.
const NOT_ACTIVE: &str = "JG1577";

/// The front's code of a product with a wall the developer founded with their own key.
const OWN_KEYED: &str = "JG1578";

/// The route of the products.
const PRODUCTS: &str = "/v1/platform/products";

/// A developer started with their organization, under ids issued here and carried to the front.
#[derive(Debug, Clone)]
struct Owner {
    developer: Uuid,
    organization: Uuid,
}

impl Owner {
    /// A developer and their organization started on the platform wall: the developer owns it.
    fn started(server: &Server, account: &str, organization: &str) -> Result<Self, Failure> {
        let owner = Self { developer: id::issue(), organization: id::issue() };
        let body = json!({"account": account, "organization": organization, "carried": {"developer": owner.developer.to_string(), "organization": owner.organization.to_string()}});
        let _started = server.platform("POST", "/v1/platform/developer", Some(&body))?.text("developer", "the developer started")?;
        Ok(owner)
    }

    /// The body of a product of this owner's organization named `name`, under the id `product`, whose project wall's body is `project`.
    fn product_body(self, name: &str, product: Uuid, project: &Value) -> Value {
        json!({"developer": self.developer.to_string(), "organization": self.organization.to_string(), "name": name, "product": product.to_string(), "project": project})
    }
}

/// A product whose project wall the front founded, and the secrets of the two keys its owner ordered.
struct Made {
    owner: Owner,
    product: Uuid,
    project: Uuid,
    sandbox: String,
    production: String,
}

impl Made {
    /// A product of `owner`'s organization whose project wall sends no key: the front founds it with the product's keeper.
    fn founded(server: &Server, owner: Owner) -> Result<Self, Failure> {
        let (product, project) = (id::issue(), server.issued(&Environment::Live)?);
        let _created = server.platform("POST", PRODUCTS, Some(&owner.clone().product_body("Notes", product, &json!({"wall": project.to_string()}))))?.text("product", "the product made")?;
        let shown_secret = |which: &str| -> Result<String, Failure> {
            server.platform("POST", &format!("{PRODUCTS}/{product}/keys"), Some(&key_order(&owner.developer, which, "read-write")))?.text("secret", "a key ordered")
        };
        let (sandbox, production) = (shown_secret("sandbox")?, shown_secret("production")?);
        Ok(Self { owner, product, project, sandbox, production })
    }

    /// The owner's sandbox wall, founded by the front under the sealed project.
    fn sandbox_wall(&self, server: &Server) -> Result<String, Failure> {
        let _signed = server.seal(self.project, &Environment::Live)?;
        self.joined(server, server.issued(&Environment::Sandbox)?)?.text("sandbox_wall", "the sandbox wall founded")
    }

    /// The product's live wall, founded by the front under the sealed project.
    fn live_wall(&self, server: &Server) -> Result<String, Failure> {
        let _signed = server.seal(self.project, &Environment::Live)?;
        self.lived(server, server.issued(&Environment::Live)?)?.text("live_wall", "the live wall founded")
    }

    /// The owner's join with the sandbox wall `wall`: the front's answer.
    fn joined(&self, server: &Server, wall: Uuid) -> Result<Reply, Failure> {
        let body = json!({"developer": self.owner.developer.to_string(), "sandbox": {"wall": wall.to_string()}});
        server.platform("POST", &format!("{PRODUCTS}/{}/members", self.product), Some(&body))
    }

    /// The product's live wall `wall` asked for: the front's answer.
    fn lived(&self, server: &Server, wall: Uuid) -> Result<Reply, Failure> {
        let body = json!({"developer": self.owner.developer.to_string(), "live": {"wall": wall.to_string()}});
        server.platform("POST", &format!("{PRODUCTS}/{}/live", self.product), Some(&body))
    }
}

/// A new sandbox key of `product` ordered for `developer`: the front's answer.
fn new_key(server: &Server, product: Uuid, developer: Uuid) -> Result<Reply, Failure> {
    server.platform("POST", &format!("{PRODUCTS}/{product}/keys"), Some(&key_order(&developer, "sandbox", "read-write")))
}

/// The delete of `product` ordered for `developer`: the front's answer.
fn deleted(server: &Server, product: Uuid, developer: Uuid) -> Result<Reply, Failure> {
    server.platform("POST", &format!("{PRODUCTS}/{product}/delete"), Some(&json!({"developer": developer.to_string()})))
}

/// The answer must be the product, closed.
fn closed(reply: &Reply, product: Uuid, what: &str) -> Result<(), Failure> {
    if reply.status == 200 && reply.body == json!({"product": product.to_string(), "state": "closed"}) { Ok(()) } else { Err(Failure::unequal("the product, closed", &(200, product), reply).within(what)) }
}

/// The key of `text` refused `KeyEnded` by its place read.
fn place_ended(server: &Server, text: &str, what: &str) -> Result<(), Failure> {
    let placed = place_read(server, &serve::keys::Secret::parse(text)?)?;
    let code = placed.body.get("code").and_then(Value::as_str);
    if placed.status == 403 && code == Some(KEY_ENDED) {
        Ok(())
    } else if placed.status == 200 {
        Err(Failure::unequal("the place of the ended key", "nowhere", &placed).within(what))
    } else {
        Err(Failure::unequal("the refusal of the ended key", KEY_ENDED, &placed).within(what))
    }
}

/// The owner deletes a product with its project, live and sandbox walls: the answer names it closed, each of its keys that signed on its
/// project wall and on its environment's wall before is refused `KeyEnded` (JG409) on both after, and its place read too; a new key, a
/// live wall and a member's sandbox wall are refused `ProductNotActive` (JG1577).
#[test]
fn correct_the_owner_deletes_a_product_and_its_keys_answer_ended() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Made::founded(&server, Owner::started(&server, "dev@example.test", "Notes Inc")?)?;
    let _sandbox_wall = made.sandbox_wall(&server)?;
    let _live_wall = made.live_wall(&server)?;
    let keys = [("sandbox", Signing::placed(&server, &made.sandbox)?, &made.sandbox), ("production", Signing::placed(&server, &made.production)?, &made.production)];
    for (which, key, _text) in &keys {
        key.starts(&server, &key.project, made.project)?.applied(&format!("the {which} key on the project wall before the delete"))?;
        key.starts(&server, &key.wall()?, made.project)?.applied(&format!("the {which} key on its wall before the delete"))?;
    }
    closed(&deleted(&server, made.product, made.owner.developer)?, made.product, "the owner's delete")?;
    for (which, key, text) in &keys {
        key.starts(&server, &key.project, made.project)?.refused(403, KEY_ENDED, &format!("the {which} key on the project wall after the delete"))?;
        key.starts(&server, &key.wall()?, made.project)?.refused(403, KEY_ENDED, &format!("the {which} key on its wall after the delete"))?;
        place_ended(&server, text, &format!("the {which} key after the delete"))?;
    }
    new_key(&server, made.product, made.owner.developer)?.refused(409, NOT_ACTIVE, "a new key of the deleted product")?;
    made.joined(&server, server.issued(&Environment::Sandbox)?)?.refused(409, NOT_ACTIVE, "a sandbox wall of the deleted product")?;
    made.lived(&server, server.issued(&Environment::Live)?)?.refused(409, NOT_ACTIVE, "a live wall of the deleted product")
}

/// A developer who owns another organization is refused `ProductNotOwned` (JG1576), and the product stands: its key still signs and a
/// new key is still made for its owner.
#[test]
fn enforced_a_developer_who_is_not_the_owner_is_refused() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Made::founded(&server, Owner::started(&server, "dev@example.test", "Notes Inc")?)?;
    let other = Owner::started(&server, "other@example.test", "Other Inc")?;
    deleted(&server, made.product, other.developer)?.refused(403, NOT_OWNED, "the delete ordered by another organization's owner")?;
    let key = Signing::placed(&server, &made.sandbox)?;
    key.starts(&server, &key.project, made.project)?.applied("the product's key after the refused delete")?;
    let _made = new_key(&server, made.product, made.owner.developer)?.text("secret", "a new key after the refused delete")?;
    Ok(())
}

/// A product whose project wall the developer founded with their own key is refused `ProductWallOwnKeyed` (JG1578) before any act, sent
/// once or twice: it stands active, since a new key is refused for the keys it holds (`ProductKeysUnheld`, JG1539) and not for its state
/// (JG1577), and the developer's own key still signs on its project wall.
#[test]
fn enforced_a_product_with_a_wall_of_the_developers_own_key_is_refused_and_unchanged() -> Result<(), Failure> {
    let server = Server::start()?;
    let owner = Owner::started(&server, "dev@example.test", "Notes Inc")?;
    let project = server.issued(&Environment::Live)?;
    let founder = Founder::of(project)?;
    let at = Where { wall: project, agent: founder.agent() };
    let (origin, key, seed) = (id::issue(), id::issue(), secret());
    let place = Place::new(project, KeyIds::new(origin, key, at.agent), id::issue());
    let first = OriginKey::new(|named| place.key().named(named), &seed)?;
    let public = first.public();
    let signer = place.signer(first, id::issue())?;
    let founding = founder.command(signer, "founds the wall", &[contract::state::declared(STATE)?])?;
    let wall = json!({
        "wall": project.to_string(),
        "command": base64(&Command::encode(&founding)?),
        "key": {"origin": origin.to_string(), "id": key.to_string(), "agent": at.agent.to_string(), "public": base64(&public.bytes())},
    });
    let product = id::issue();
    let _created = server.platform("POST", PRODUCTS, Some(&owner.clone().product_body("Notes", product, &wall)))?.text("product", "the product founded with the developer's own key")?;
    deleted(&server, product, owner.developer)?.refused(409, OWN_KEYED, "the delete of a product whose project wall the developer's key founded")?;
    deleted(&server, product, owner.developer)?.refused(409, OWN_KEYED, "the same delete sent again")?;
    new_key(&server, product, owner.developer)?.refused(409, KEYS_UNHELD, "a new key of the product after the refused delete")?;
    Signing::drawn(origin, key, seed, at.clone()).starts(&server, &at, project)?.applied("the developer's own key after the refused delete")
}

/// A delete sent again answers the same as the first, and the key it ended stays ended; a product recorded without a wall is deleted
/// with nothing to end, and refuses a new key after.
#[test]
fn correct_a_delete_sent_again_answers_the_same() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Made::founded(&server, Owner::started(&server, "dev@example.test", "Notes Inc")?)?;
    let key = Signing::placed(&server, &made.sandbox)?;
    let first = deleted(&server, made.product, made.owner.developer)?;
    closed(&first, made.product, "the first delete")?;
    let again = deleted(&server, made.product, made.owner.developer)?;
    if again != first {
        return Err(Failure::unequal("the delete sent again", &first, &again));
    }
    key.starts(&server, &key.project, made.project)?.refused(403, KEY_ENDED, "the product's key after the delete sent again")?;
    let body = json!({"developer": made.owner.developer.to_string(), "organization": made.owner.organization.to_string(), "name": "Recorded"});
    let recorded = id::parse(&server.platform("POST", PRODUCTS, Some(&body))?.text("product", "a product recorded without a wall")?)?;
    closed(&deleted(&server, recorded, made.owner.developer)?, recorded, "the delete of a product recorded without a wall")?;
    new_key(&server, recorded, made.owner.developer)?.refused(409, NOT_ACTIVE, "a new key of the deleted recorded product")
}
