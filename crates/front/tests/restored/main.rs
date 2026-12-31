//! A product restored after its delete, and the grants its platform administration agent restores it with, over real HTTP (design.md
//! section 8: "a superuser may do on a product wall what its developer does"; ADR 0017, points 1 and 3; founder, 2026-12-21: "ok" to the
//! platform's administration beginning a new key on a product wall on which every key has ended). Tests use no assert macro
//! (clippy.toml): each returns `Result<(), Failure>`. The harness and what it makes are the carried target's own, held once.

#[path = "../carried/harness.rs"]
mod harness;
#[path = "../carried/made.rs"]
mod made;

use crate::harness::{Developer, Reply, Server, Stores, Where, place_read};
use crate::made::{Ids, Listed, PRODUCTS, listed, name_shown, secret, started_unit};
use action::operation::Operation;
use base::id::{self, Uuid};
use contract::place::{KeyIds, Place};
use contract::wire::{Asked, ProofBody};
use engine::command::{Command, NewGrant};
use engine::grant::{Clause, operations};
use engine::seeds::WEBHOOK_KEY_KIND;
use node::link::Named;
use serde_json::{Value, json};
use serve::keys::Secret;
use std::collections::{BTreeMap, BTreeSet};
use support::failure::Failure;
use trigger::claim::{Claim, Custom};

/// The trigger unit's code of a key that ended.
const KEY_ENDED: &str = "JG409";

/// A product with its three walls, and the secrets of the two keys its developer ordered.
struct Whole {
    ids: Ids,
    project: Uuid,
    secrets: [String; 2],
}

impl Whole {
    fn made(server: &Server<'_>) -> Result<Self, Failure> {
        let ids = Ids::issued();
        let _started = ids.start(server, "dev@example.test", "Notes Inc")?.id("developer", "the developer started")?;
        let (project, _created) = ids.found(server, "Notes")?;
        let secrets = [secret(server, &ids, "sandbox")?, secret(server, &ids, "production")?];
        let (_sandbox_wall, _live_wall) = (ids.sandbox(server, project)?, ids.live(server, project)?);
        Ok(Self { ids, project, secrets })
    }

    /// The order `order` of the owner on the product: the front's answer.
    fn ordered(&self, server: &Server<'_>, order: &str) -> Result<Reply, Failure> {
        server.platform("POST", &format!("{PRODUCTS}/{}/{order}", self.ids.product), Some(&json!({"developer": self.ids.developer.to_string()})))
    }

    /// The product deleted, then restored by its owner: the secrets of its new keys, each of which signs on the project wall and on its
    /// environment's wall, while every key that stood before the delete stays ended on both. The two new keys are the only ones that stand.
    fn restored_after_delete(&self, server: &Server<'_>) -> Result<(), Failure> {
        let old = [Developer::of(server, &self.secrets[0])?, Developer::of(server, &self.secrets[1])?];
        if self.ordered(server, "delete")?.text("state", "the owner's delete")? != "closed" {
            return Err(Failure::missing("closed product", &self.ids));
        }
        let restored = self.ordered(server, "restore")?;
        if restored.text("state", "the restore after the delete")? != "active" {
            return Err(Failure::unequal("the product after its restore", "active", &restored));
        }
        let shown = restored.body.get("keys").and_then(Value::as_array).ok_or_else(|| Failure::missing("keys", &restored))?;
        let mut fresh = BTreeSet::new();
        for key in shown {
            let text = key.get("secret").and_then(Value::as_str).ok_or_else(|| Failure::missing("secret", key))?;
            let developer = Developer::of(server, text)?;
            for at in [developer.project.clone(), developer.wall()?] {
                let _started = started_unit(server, &developer, &at, self.project)?.applied("a key of the restore on its wall")?;
            }
            let _new = fresh.insert(Secret::parse(text)?.key());
        }
        for key in &old {
            for at in [key.project.clone(), key.wall()?] {
                started_unit(server, key, &at, self.project)?.refused(403, KEY_ENDED, "a key of before the delete, after the restore")?;
            }
        }
        for text in &self.secrets {
            place_read(server, &Secret::parse(text)?)?.refused(403, KEY_ENDED, "the place of a key of before the delete")?;
        }
        let standing = self.standing(server)?;
        if fresh.len() == 2 && standing == fresh { Ok(()) } else { Err(Failure::unequal("the two keys of the restore, standing alone", &fresh, &standing)) }
    }

    /// The keys of the product the engine lists that did not end.
    fn standing(&self, server: &Server<'_>) -> Result<BTreeSet<Uuid>, Failure> {
        let reply = server.platform("GET", &format!("{PRODUCTS}/{}/keys", self.ids.product), None)?;
        let keys = reply.body.get("keys").and_then(Value::as_array).ok_or_else(|| Failure::missing("keys", &reply))?;
        keys.iter().filter(|key| key.get("ended").is_none()).map(|key| Ok(id::parse(key.get("key").and_then(Value::as_str).ok_or_else(|| Failure::missing("key id", key))?)?)).collect()
    }
}

/// The grant nodes `agent` holds now on the wall `at`, each with the number of its operation, as the wall answers the developer whose
/// secret's text is `text`.
fn grants(server: &Server<'_>, text: &str, at: &Where, agent: Uuid) -> Result<BTreeMap<Uuid, i64>, Failure> {
    let path = format!("/v1/walls/{}/agents/{agent}/keys", at.wall);
    let secret = Secret::parse(text)?;
    let (key, place, claim) = (secret.signing(at.agent)?, Place::new(at.wall, KeyIds::new(secret.origin(), secret.key(), at.agent), id::issue()), id::issue());
    let received = Claim::new(&key, |name| place.named(claim, &name), Asked::AgentKeys.request(at.wall, "GET", &path, &[])?, Custom::Absent)?.sign(&key)?;
    let reply = server.send("GET", &path, Some(&ProofBody::shown(&received)), None)?;
    let mut held = BTreeMap::new();
    for grant in reply.body.get("grants").and_then(Value::as_array).ok_or_else(|| Failure::missing("grants", &reply))? {
        if grant.get("held").and_then(Value::as_bool) == Some(true) {
            let node = id::parse(grant.get("node").and_then(Value::as_str).ok_or_else(|| Failure::missing("grant node", grant))?)?;
            let _new = held.insert(node, grant.get("operation").and_then(Value::as_i64).ok_or_else(|| Failure::missing("operation", grant))?);
        }
    }
    Ok(held)
}

/// The number of every operation, once each, in order: what a wall's first agent is founded with.
fn every() -> Vec<i64> {
    operations().map(|operation| operation.number()).collect()
}

/// The operations of `held`, in order, one for each grant node.
fn numbers(held: &BTreeMap<Uuid, i64>) -> Vec<i64> {
    let mut numbers: Vec<i64> = held.values().copied().collect();
    numbers.sort_unstable();
    numbers
}

/// The administration agent of the project wall of `at`: the one agent the wall started beside its first.
fn administration(stores: &Stores, at: &Where) -> Result<Uuid, Failure> {
    let started: Vec<Uuid> = stores.units(at.wall, "Agent")?.into_iter().filter(|agent| *agent != at.agent).collect();
    match started.as_slice() {
        [agent] => Ok(*agent),
        others => Err(Failure::missing("one agent beside the wall's first", &others)),
    }
}

/// A product deleted is restored by its owner's order, its old keys staying ended, and it is the organization's one product as before.
#[test]
fn correct_a_deleted_product_is_restored_with_new_keys_and_its_old_keys_stay_ended() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let whole = Whole::made(&server)?;
    let platform = server.platform_wall()?;
    let before = stores.nodes(platform)?;
    whole.restored_after_delete(&server)?;
    let (want, got) = (vec![(whole.ids.product, Listed { name: name_shown("Notes")?, project_wall: true, live_wall: true })], listed(&server, whole.ids.organization)?);
    let after = stores.nodes(platform)?;
    if got == want && after == before { Ok(()) } else { Err(Failure::unequal("the organization's one product and the platform's memberships", &(want, before), &(got, after))) }
}

/// The administration agent holds each operation the wall's first agent holds, once. On a wall whose agent holds only what it was given
/// before (Read, `BeginKey`, and Start of one kind), the front's next start gives it what it lacks and takes it out of the narrower
/// grant, a start after that changes nothing, and the product is then restored after its delete.
#[test]
fn enforced_an_existing_walls_administration_agent_gains_the_first_agents_grants_once() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let whole = Whole::made(&server)?;
    let text = &whole.secrets[0];
    let developer = Developer::of(&server, text)?;
    let at = developer.project.clone();
    let agent = administration(&stores, &at)?;
    let founded = grants(&server, text, &at, agent)?;
    if numbers(&founded) != every() || numbers(&grants(&server, text, &at, at.agent)?) != every() {
        return Err(Failure::unequal("the operations the administration agent holds, the first agent's", &every(), &founded));
    }
    let named = Named::Unit(agent);
    let kept = [Operation::Read.number(), Operation::BeginKey.number()];
    let mut command = Command::new(developer.signer(&at)?, String::from("leaves the administration agent what it held before"), Vec::new())?;
    command = command.creating_grant(&NewGrant::new(Operation::Start, &named).within(Clause::Kind(String::from(WEBHOOK_KEY_KIND))))?;
    // An act that creates a grant calls Grant alone, so the grants are left in an act after it.
    let _narrowed = Developer::act(&server, &at, &command)?.applied("the administration agent's grant of one kind")?;
    command = Command::new(developer.signer(&at)?, String::from("takes the administration agent out of its wider grants"), Vec::new())?;
    for (node, operation) in &founded {
        if !kept.contains(operation) {
            command = command.leaving(&named, &Named::Node(*node));
        }
    }
    let _left = Developer::act(&server, &at, &command)?.applied("the administration agent left with its earlier grants")?;
    let earlier = grants(&server, text, &at, agent)?;
    let want = vec![Operation::Start.number(), Operation::BeginKey.number(), Operation::Read.number()];
    if numbers(&earlier) != want {
        return Err(Failure::unequal("the operations left", &want, &earlier));
    }
    // The sealer signs the acts before the front stops: a unit of an act past the anchored head is held out at the next start.
    let _signed = server.seal(at.wall, &contract::wire::Environment::Live)?;
    let mut server = server;
    server.kill()?;
    let server = Server::start(&stores)?;
    let gained = grants(&server, text, &at, agent)?;
    let narrower = earlier.iter().filter(|(_node, operation)| **operation == Operation::Start.number()).any(|(node, _operation)| gained.contains_key(node));
    if numbers(&gained) != every() || narrower {
        return Err(Failure::unequal("the operations gained at the front's start, each over the whole wall", &every(), &gained));
    }
    let _signed_again = server.seal(at.wall, &contract::wire::Environment::Live)?;
    drop(server);
    let server = Server::start(&stores)?;
    let again = grants(&server, text, &at, agent)?;
    if again != gained {
        return Err(Failure::unequal("the grants after one start more", &gained, &again));
    }
    whole.restored_after_delete(&server)
}
