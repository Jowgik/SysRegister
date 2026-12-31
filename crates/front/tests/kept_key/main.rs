//! The key the engine keeps for each project (`serve::keeper`; founder, 2026-12-03: "yes, do it like supabase and follow the list"), over
//! real HTTP: a signed-in owner who holds no secret is made a new one and ends an old one, before and after a restart; nobody else is; and
//! a product's creation, its sandbox wall and its live wall, stopped by a crash at any moment, are finished by the same request, with no
//! key standing that nobody was shown. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

#[path = "../carried/harness.rs"]
mod harness;
#[path = "../carried/made.rs"]
mod made;
mod stopped;
mod invited;
mod owner;

use crate::harness::{Developer, Reply, Server, Stores, place_read};
use crate::made::{Ids, PRODUCTS, secret, started_unit};
use base::id::{self, Uuid};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use support::failure::Failure;
use support::project::key_order;

/// The trigger unit's code of a key that ended.
const KEY_ENDED: &str = "JG409";

/// The trigger unit's code of a key no product states.
const KEY_UNKNOWN: &str = "JG405";

/// The front's code of a product that holds no key the front made for this developer.
const KEYS_UNHELD: &str = "JG1539";

/// The route of the product's keys.
pub(crate) fn keys_route(product: Uuid) -> String {
    format!("{PRODUCTS}/{product}/keys")
}

/// The answer of a new key of `environment`, ordered for `developer`.
pub(crate) fn new_key(server: &Server<'_>, product: Uuid, developer: Uuid, environment: &str) -> Result<Reply, Failure> {
    server.platform("POST", &keys_route(product), Some(&key_order(&developer, environment, "read-write")))
}

/// The end of a key, ordered for `developer`.
pub(crate) fn end_key(server: &Server<'_>, product: Uuid, key: Uuid, developer: Uuid) -> Result<Reply, Failure> {
    server.platform("POST", &format!("{}/{key}/end", keys_route(product)), Some(&json!({"developer": developer.to_string()})))
}

/// The keys the engine lists for a product: those that stand, and those that ended.
pub(crate) fn listed_keys(server: &Server<'_>, product: Uuid) -> Result<(BTreeSet<Uuid>, BTreeSet<Uuid>), Failure> {
    let reply = server.platform("GET", &keys_route(product), None)?;
    if reply.status != 200 || reply.body.to_string().contains("secret") {
        return Err(Failure::unequal("the keys", "200 and no secret", &reply));
    }
    let (mut standing, mut ended) = (BTreeSet::new(), BTreeSet::new());
    for key in reply.body.get("keys").and_then(Value::as_array).ok_or_else(|| Failure::missing("keys", &reply))? {
        let named = id::parse(key.get("key").and_then(Value::as_str).ok_or_else(|| Failure::missing("key id", key))?)?;
        let _new = if key.get("ended").is_some() { ended.insert(named) } else { standing.insert(named) };
    }
    Ok((standing, ended))
}

/// The id of the key a secret's text holds.
pub(crate) fn id_of(text: &str) -> Result<Uuid, Failure> {
    Ok(serve::keys::Secret::parse(text)?.key())
}

/// The key of `text` signs an act on the project wall and one on its environment's wall.
pub(crate) fn signs(server: &Server<'_>, text: &str, project: Uuid, what: &str) -> Result<(), Failure> {
    let developer = Developer::of(server, text)?;
    let _on_project = started_unit(server, &developer, &developer.project, project)?.applied(&format!("{what} on the project wall"))?;
    let _on_wall = started_unit(server, &developer, &developer.wall()?, project)?.applied(&format!("{what} on its environment's wall"))?;
    Ok(())
}

/// A product with its three walls, and the secrets of the two keys its developer ordered.
struct Whole {
    ids: Ids,
    project: Uuid,
    sandbox: String,
    production: String,
}

impl Whole {
    fn made(server: &Server<'_>) -> Result<Self, Failure> {
        let ids = Ids::issued();
        let _started = ids.start(server, "dev@example.test", "Notes Inc")?.id("developer", "the developer started")?;
        let (project, _created) = ids.found(server, "Notes")?;
        let (sandbox, production) = (secret(server, &ids, "sandbox")?, secret(server, &ids, "production")?);
        let (_sandbox_wall, _live_wall) = (ids.sandbox(server, project)?, ids.live(server, project)?);
        Ok(Self { ids, project, sandbox, production })
    }
}

/// A person who lost every secret is made a new one of each environment with no old one, by an engine started again since the project was
/// made: the new keys sign on the project and on their walls, the old ones stand until each is ended, and an ended one is refused on both.
#[test]
fn correct_an_owner_who_holds_no_secret_is_made_a_new_one_and_ends_the_old() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let Whole { ids, project, sandbox, production } = Whole::made(&server)?;
    drop(server);
    let server = Server::start(&stores)?;
    for (environment, old) in [("sandbox", &sandbox), ("production", &production)] {
        let made = new_key(&server, ids.product, ids.developer, environment)?;
        let fresh = made.text("secret", "a new key")?;
        if made.text("environment", "a new key")? != environment || made.id("key", "a new key")? != id_of(&fresh)? {
            return Err(Failure::missing("key of the environment under the id its secret holds", &made).within(&environment));
        }
        signs(&server, &fresh, project, &format!("the new {environment} key"))?;
        signs(&server, old, project, &format!("the old {environment} key before its end"))?;
        let old_key = Developer::of(&server, old)?;
        let old_wall = old_key.wall()?;
        let ended = end_key(&server, ids.product, id_of(old)?, ids.developer)?;
        if ended.id("key", "the old key's end")? != id_of(old)? || ended.body.get("ended").is_none() {
            return Err(Failure::unequal("the old key", "answered ended", &ended));
        }
        let again = end_key(&server, ids.product, id_of(old)?, ids.developer)?;
        if again.body != ended.body || again.status != 200 {
            return Err(Failure::unequal("an end sent again", &ended, &again));
        }
        started_unit(&server, &old_key, &old_key.project, project)?.refused(403, KEY_ENDED, "the ended key on the project wall")?;
        started_unit(&server, &old_key, &old_wall, project)?.refused(403, KEY_ENDED, "the ended key on its wall")?;
        signs(&server, &fresh, project, &format!("the new {environment} key after the old one's end"))?;
    }
    let (standing, ended) = listed_keys(&server, ids.product)?;
    if standing.len() != 2 || ended != BTreeSet::from([id_of(&sandbox)?, id_of(&production)?]) {
        return Err(Failure::unequal("two standing keys and the two old ones ended", &(2, 2), &(standing, ended)));
    }
    Ok(())
}

/// A key made before its environment's wall is founded is begun on that wall when it is, and one ended before is not.
#[test]
fn correct_a_wall_founded_later_holds_the_keys_that_stand() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let ids = Ids::issued();
    let _started = ids.start(&server, "dev@example.test", "Notes Inc")?.id("developer", "the developer started")?;
    let (project, _created) = ids.found(&server, "Notes")?;
    let old = secret(&server, &ids, "sandbox")?;
    let fresh = new_key(&server, ids.product, ids.developer, "sandbox")?.text("secret", "a new key")?;
    let _ended = end_key(&server, ids.product, id_of(&old)?, ids.developer)?.id("key", "the old key's end")?;
    let _wall = ids.sandbox(&server, project)?;
    signs(&server, &fresh, project, "the new key on the wall founded after it")?;
    let placed = place_read(&server, &serve::keys::Secret::parse(&old)?)?;
    let code = placed.body.get("code").and_then(Value::as_str);
    if placed.status == 403 && code == Some(KEY_ENDED) {
        Ok(())
    } else if placed.status == 200 {
        Err(Failure::unequal("the place of the ended key", "nowhere", &placed))
    } else {
        Err(Failure::unequal("the refusal of the ended key", KEY_ENDED, &placed))
    }
}

/// Only the portal orders a key, and only for the developer who holds the product's keys: an order with no proof, for another developer,
/// for a product that is not there, for another product's key or for an environment that is neither is refused, and no key is made or ended.
#[test]
fn enforced_nobody_but_the_keyholder_is_made_a_key_or_ends_one() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let first = Whole::made(&server)?;
    let second = Whole::made(&server)?;
    let wall = server.platform_wall()?;
    let before = (listed_keys(&server, first.ids.product)?, listed_keys(&server, second.ids.product)?, stores.nodes(wall)?);
    let key = id_of(&first.production)?;
    let body = key_order(&first.ids.developer, "production", "read-write");
    let unsigned = server.send("POST", &keys_route(first.ids.product), None, Some(&body))?;
    if unsigned.status != 400 {
        return Err(Failure::unequal("the status of an order with no proof", &400, &unsigned));
    }
    new_key(&server, first.ids.product, second.ids.developer, "production")?.refused(409, KEYS_UNHELD, "a key ordered for another developer")?;
    end_key(&server, first.ids.product, key, second.ids.developer)?.refused(409, KEYS_UNHELD, "an end ordered for another developer")?;
    end_key(&server, second.ids.product, key, second.ids.developer)?.refused(403, KEY_UNKNOWN, "the end of another product's key")?;
    let nowhere = new_key(&server, id::issue(), first.ids.developer, "production")?;
    let neither = new_key(&server, first.ids.product, first.ids.developer, "staging")?;
    if nowhere.status != 404 || neither.status != 400 {
        return Err(Failure::unequal("a product that is not there and an environment that is neither", &(404, 400), &(nowhere, neither)));
    }
    let after = (listed_keys(&server, first.ids.product)?, listed_keys(&server, second.ids.product)?, stores.nodes(wall)?);
    if after == before { Ok(()) } else { Err(Failure::unequal("the keys and the memberships, none made, ended or begun", &before, &after)) }
}

/// Four orders of a key at once make four keys, each of which signs.
#[test]
fn concurrent_orders_each_make_their_own_key() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let whole = Whole::made(&server)?;
    let body = key_order(&whole.ids.developer, "sandbox", "read-write");
    let mut requests = Vec::new();
    for _each in 0_u8..4_u8 {
        requests.push(server.signed("POST", &keys_route(whole.ids.product), Some(&body))?);
    }
    let replies: Vec<Reply> = std::thread::scope(|scope| {
        let handles: Vec<_> = requests.iter().map(|request| scope.spawn(|| request.send())).collect();
        handles.into_iter().map(|handle| handle.join().map_err(|panicked| Failure::missing("end of a request's thread", &panicked)).and_then(|reply| reply)).collect::<Result<Vec<Reply>, Failure>>()
    })?;
    let mut made = BTreeSet::new();
    for reply in &replies {
        let text = reply.text("secret", "a key ordered beside others")?;
        signs(&server, &text, whole.project, "a key ordered beside others")?;
        let _new = made.insert(id_of(&text)?);
    }
    let (standing, _ended) = listed_keys(&server, whole.ids.product)?;
    if made.len() == 4 && made.is_subset(&standing) && standing.len() == 6 {
        Ok(())
    } else {
        Err(Failure::missing("four new keys beside the first two", &(made, standing)))
    }
}
