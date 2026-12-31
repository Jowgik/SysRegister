//! The orders of an owner on a product (docs/defects.md row 146; ADR 0017, points 1 and 3): its rename, its stop and its restore with new
//! keys, and a member's removal. Each is refused to anyone but the owner of the product's organization, each stands after a restart, since
//! it is read from the platform wall's record, and after a stop or a removal no key signs what it signed before.

use crate::harness::{Developer, Reply, Server, Stores, Where, place_read};
use crate::invited::invited;
use crate::made::{Ids, Listed, PRODUCTS, listed, name_shown, started_unit};
use crate::{KEY_ENDED, Whole, id_of, listed_keys, new_key, signs};
use base::id::{self, Uuid};
use contract::founding::Founder;
use contract::place::{KeyIds, Place};
use contract::state::State;
use contract::wire::Environment;
use engine::command::{Command, Starting};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use support::failure::Failure;
use trigger::key::OriginKey;

/// The front's code of a developer who is not the owner of the product's organization.
const NOT_OWNED: &str = "JG1576";

/// The front's code of a product closing or closed.
const NOT_ACTIVE: &str = "JG1577";

/// The front's code of a product its owner stopped.
const STOPPED: &str = "JG1623";

/// The front's code of a restore of a product that is not stopped.
const NOT_STOPPED: &str = "JG1624";

/// The front's code of a developer who is no member of the product.
const NO_MEMBER: &str = "JG1626";

/// The front's code of the removal of the developer who holds the product's keys.
const HOLDS_KEYS: &str = "JG1627";

/// The front's code of the sandbox wall of a member removed.
const REMOVED: &str = "JG1628";

/// The order `order` on `product`, given for `developer`: the front's answer.
fn ordered(server: &Server<'_>, product: Uuid, order: &str, developer: Uuid) -> Result<Reply, Failure> {
    server.platform("POST", &format!("{PRODUCTS}/{product}/{order}"), Some(&json!({"developer": developer.to_string()})))
}

/// The rename of `product` to `name`, ordered for `developer`: the front's answer.
fn renamed(server: &Server<'_>, product: Uuid, developer: Uuid, name: &str) -> Result<Reply, Failure> {
    server.platform("POST", &format!("{PRODUCTS}/{product}/rename"), Some(&json!({"developer": developer.to_string(), "name": name})))
}

/// The join of `developer` to `product` with the sandbox wall `wall`: the front's answer.
fn joined(server: &Server<'_>, product: Uuid, developer: Uuid, wall: Uuid) -> Result<Reply, Failure> {
    server.platform("POST", &format!("{PRODUCTS}/{product}/members"), Some(&json!({"developer": developer.to_string(), "sandbox": {"wall": wall.to_string()}})))
}

/// The answer must be a 200 with exactly this body.
fn answered(reply: &Reply, want: &Value, what: &str) -> Result<(), Failure> {
    if reply.status == 200 && reply.body == *want { Ok(()) } else { Err(Failure::unequal("the answer", &(200, want), reply).within(what)) }
}

/// The key of `developer` is refused, with this status and code, on the project wall and on its environment's wall.
fn refused_on_both(server: &Server<'_>, developer: &Developer, project: Uuid, status: u16, code: &str, what: &str) -> Result<(), Failure> {
    started_unit(server, developer, &developer.project, project)?.refused(status, code, &format!("{what} on the project wall"))?;
    started_unit(server, developer, &developer.wall()?, project)?.refused(status, code, &format!("{what} on its environment's wall"))
}

/// The secret a join's answer shows for the member.
fn member_secret(reply: &Reply) -> Result<String, Failure> {
    reply.object("key", "the join")?.get("secret").and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing("secret", reply))
}

/// The owner renames the product, sent once or twice; the platform lists the new name. Another organization's owner is refused and the name
/// stands; a product deleted is renamed by nobody.
#[test]
fn correct_the_owner_renames_a_product_and_nobody_else_does() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let Whole { ids, project: _, sandbox: _, production: _ } = Whole::made(&server)?;
    let other = Ids::issued();
    let _other = other.start(&server, "other@example.test", "Other Inc")?.id("developer", "another owner started")?;
    let holds = |name: &str| -> Result<(), Failure> {
        let (want, got) = (vec![(ids.product, Listed { name: name_shown(name)?, project_wall: true, live_wall: true })], listed(&server, ids.organization)?);
        if got == want { Ok(()) } else { Err(Failure::unequal("the organization's product, as it is listed", &want, &got)) }
    };
    renamed(&server, ids.product, other.developer, "Theirs")?.refused(403, NOT_OWNED, "a rename ordered by another organization's owner")?;
    holds("Notes")?;
    let want = json!({"product": ids.product.to_string(), "name": "Ledger"});
    answered(&renamed(&server, ids.product, ids.developer, "Ledger")?, &want, "the owner's rename")?;
    answered(&renamed(&server, ids.product, ids.developer, "Ledger")?, &want, "the same rename sent again")?;
    holds("Ledger")?;
    let _deleted = ordered(&server, ids.product, "delete", ids.developer)?.text("state", "the owner's delete")?;
    renamed(&server, ids.product, ids.developer, "Again")?.refused(409, NOT_ACTIVE, "a rename of the deleted product")
}

/// A product its owner stopped takes no write by any of its keys, no new key and no member, before and after a restart; another
/// organization's owner neither stops nor restores it. Restored, it answers one new key of each environment, which sign on its walls; the
/// keys that stood before are ended on both, and a second restore is refused.
#[test]
fn enforced_a_stopped_product_takes_no_write_and_is_restored_with_new_keys() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let Whole { ids, project, sandbox, production } = Whole::made(&server)?;
    let other = Ids::issued();
    let _other = other.start(&server, "other@example.test", "Other Inc")?.id("developer", "another owner started")?;
    let old = [("the old sandbox key", Developer::of(&server, &sandbox)?), ("the old production key", Developer::of(&server, &production)?)];
    ordered(&server, ids.product, "stop", other.developer)?.refused(403, NOT_OWNED, "a stop ordered by another organization's owner")?;
    ordered(&server, ids.product, "restore", ids.developer)?.refused(409, NOT_STOPPED, "a restore of a product in use")?;
    let stopped = json!({"product": ids.product.to_string(), "state": "stopped"});
    answered(&ordered(&server, ids.product, "stop", ids.developer)?, &stopped, "the owner's stop")?;
    answered(&ordered(&server, ids.product, "stop", ids.developer)?, &stopped, "the same stop sent again")?;
    new_key(&server, ids.product, ids.developer, "sandbox")?.refused(409, STOPPED, "a new key of the stopped product")?;
    joined(&server, ids.product, other.developer, server.issued(&Environment::Sandbox)?)?.refused(409, STOPPED, "a member of the stopped product")?;
    for (what, key) in &old {
        refused_on_both(&server, key, project, 409, STOPPED, what)?;
    }
    drop(server);
    let server = Server::start(&stores)?;
    for (what, key) in &old {
        refused_on_both(&server, key, project, 409, STOPPED, &format!("{what} after a restart"))?;
    }
    ordered(&server, ids.product, "restore", other.developer)?.refused(403, NOT_OWNED, "a restore ordered by another organization's owner")?;
    let restored = ordered(&server, ids.product, "restore", ids.developer)?;
    if restored.text("state", "the owner's restore")? != "active" {
        return Err(Failure::unequal("the product after the owner's restore", "active", &restored));
    }
    let made = restored.body.get("keys").and_then(Value::as_array).ok_or_else(|| Failure::missing("keys", &restored))?;
    let secrets = made.iter().map(|key| key.get("secret").and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing("secret", key))).collect::<Result<Vec<String>, Failure>>()?;
    for text in &secrets {
        signs(&server, text, project, "a key of the restore")?;
    }
    for (what, key) in &old {
        refused_on_both(&server, key, project, 403, KEY_ENDED, &format!("{what} after the restore"))?;
    }
    let (standing, _ended) = listed_keys(&server, ids.product)?;
    let shown_keys = secrets.iter().map(|text| id_of(text)).collect::<Result<BTreeSet<Uuid>, Failure>>()?;
    if standing != shown_keys || shown_keys.len() != 2 {
        return Err(Failure::unequal("the two keys the restore showed, standing alone", &shown_keys, &standing));
    }
    ordered(&server, ids.product, "restore", ids.developer)?.refused(409, NOT_STOPPED, "a second restore")
}

/// A stopped product is deleted as one in use, and its restore answers active with the old key ended.
#[test]
fn correct_a_stopped_product_is_deleted_and_restored_after() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let Whole { ids, project, sandbox, production: _ } = Whole::made(&server)?;
    let key = Developer::of(&server, &sandbox)?;
    let _stopped = ordered(&server, ids.product, "stop", ids.developer)?.text("state", "the owner's stop")?;
    answered(&ordered(&server, ids.product, "delete", ids.developer)?, &json!({"product": ids.product.to_string(), "state": "closed"}), "the delete of the stopped product")?;
    refused_on_both(&server, &key, project, 403, KEY_ENDED, "the key of the deleted product")?;
    ordered(&server, ids.product, "stop", ids.developer)?.refused(409, NOT_ACTIVE, "a stop of the deleted product")?;
    let restored = ordered(&server, ids.product, "restore", ids.developer)?;
    if restored.text("state", "the restore of the deleted product")? != "active" {
        return Err(Failure::unequal("the product after the restore of the deleted product", "active", &restored));
    }
    refused_on_both(&server, &key, project, 403, KEY_ENDED, "the old key after the restore of the deleted product")
}

/// A key a member begins on the project wall with their own: a second way in, made under ids and a seed drawn here.
struct Further {
    place: Place,
    seed: Vec<u8>,
}

impl Further {
    /// The key begun at `at` by an act `member` signs.
    fn begun(server: &Server<'_>, member: &Developer, at: &Where) -> Result<Self, Failure> {
        let seed: Vec<u8> = id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect();
        let further = Self { place: Place::new(at.wall, KeyIds::new(id::issue(), id::issue(), at.agent), id::issue()), seed };
        let command = Command::new(member.signer(at)?, String::from("begins a second key"), Vec::new())?.beginning_key(further.key()?.public());
        let _begun = Developer::act(server, at, &command)?.applied("the member's second key begun")?;
        Ok(further)
    }

    fn key(&self) -> Result<OriginKey, Failure> {
        Ok(OriginKey::new(|named| self.place.key().named(named), &self.seed)?)
    }

    /// A unit of the project's Agent kind started on the project wall by this key: the front's answer.
    fn starts(&self, server: &Server<'_>, at: &Where) -> Result<Reply, Failure> {
        let starting = Starting::of_version(&Founder::agent_kind(at.wall)?)?.stating(State::Active.stated()?);
        let signer = self.place.signer(self.key()?, id::issue())?;
        Developer::act(server, at, &Command::new(signer, String::from("starts a unit"), Vec::new())?.starting(starting))
    }
}

/// A member the owner removes loses every way in: the key the front made them, on the project wall and on their sandbox wall, and the key
/// they began on the project wall with it, each refused `KeyEnded` before and after a restart. The owner's keys and walls are untouched.
/// The removed wall is joined again by nobody, and the same developer joins again with a new wall and a new key.
#[test]
fn enforced_a_removed_member_loses_every_way_in_and_the_owner_none() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let Whole { ids, project, sandbox, production } = Whole::made(&server)?;
    let member = id::issue();
    let _invited = invited(&server, ids.organization, "member@example.test", member)?.id("developer", "the member started")?;
    let wall = server.issued(&Environment::Sandbox)?;
    let text = member_secret(&joined(&server, ids.product, member, wall)?)?;
    signs(&server, &text, project, "the member's key before the removal")?;
    let theirs = Developer::of(&server, &text)?;
    let further = Further::begun(&server, &theirs, &theirs.project)?;
    let _further = further.starts(&server, &theirs.project)?.applied("the member's second key before the removal")?;
    let removal = |who: Uuid| format!("members/{who}/remove");
    ordered(&server, ids.product, &removal(member), member)?.refused(403, NOT_OWNED, "a removal ordered by a member")?;
    ordered(&server, ids.product, &removal(id::issue()), ids.developer)?.refused(404, NO_MEMBER, "the removal of nobody")?;
    ordered(&server, ids.product, &removal(ids.developer), ids.developer)?.refused(409, HOLDS_KEYS, "the removal of the keyholder")?;
    signs(&server, &text, project, "the member's key after the refused removals")?;
    let want = json!({"product": ids.product.to_string(), "developer": member.to_string(), "state": "removed"});
    answered(&ordered(&server, ids.product, &removal(member), ids.developer)?, &want, "the owner's removal")?;
    answered(&ordered(&server, ids.product, &removal(member), ids.developer)?, &want, "the same removal sent again")?;
    let lost = |server: &Server<'_>, when: &str| -> Result<(), Failure> {
        refused_on_both(server, &theirs, project, 403, KEY_ENDED, &format!("the member's key {when}"))?;
        further.starts(server, &theirs.project)?.refused(403, KEY_ENDED, &format!("the member's second key {when}"))?;
        let placed = place_read(server, &serve::keys::Secret::parse(&text)?)?;
        let code = placed.body.get("code").and_then(Value::as_str);
        if placed.status == 403 && code == Some(KEY_ENDED) {
            Ok(())
        } else if placed.status == 200 {
            Err(Failure::unequal("the place of the member's key", "nowhere", &placed).within(when))
        } else {
            Err(Failure::unequal("the refusal of the member's key", KEY_ENDED, &placed).within(when))
        }
    };
    lost(&server, "after the removal")?;
    drop(server);
    let server = Server::start(&stores)?;
    lost(&server, "after a restart")?;
    signs(&server, &sandbox, project, "the owner's sandbox key after the removal")?;
    signs(&server, &production, project, "the owner's production key after the removal")?;
    joined(&server, ids.product, member, wall)?.refused(409, REMOVED, "a join with the removed wall")?;
    let again = server.issued(&Environment::Sandbox)?;
    let fresh = member_secret(&joined(&server, ids.product, member, again)?)?;
    signs(&server, &fresh, project, "the key of the member who joined again")
}
