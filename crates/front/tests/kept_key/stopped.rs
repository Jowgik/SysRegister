//! A crash of the engine, or of its caller, at any moment of a product's creation: a whole request is timed first, then each round kills a
//! front at a later share of that time, and the last one kills it after an answer its caller never read. Another front is started on the
//! same databases and the creation is finished as the console does, under the same ids and the same walls.

use crate::harness::{Reply, Server, Signed, Stores};
use crate::made::{Ids, Listed, PRODUCTS, listed, name_shown, passed_now, secret};
use crate::{end_key, id_of, listed_keys, new_key, signs};
use base::id::Uuid;
use contract::wire::Environment;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::io::Write as _;
use std::time::{Duration, Instant};
use support::failure::Failure;

/// The front's code of a product id it holds already.
const PRODUCT_HELD: &str = "JG1575";

/// The shares a request's whole time is cut into: one round kills the front at each, from before its first act to its end.
const SHARES: u32 = 16;

/// When a round's front is killed.
#[derive(Debug, Clone)]
enum Moment {
    /// This many of `SHARES` of the request's whole time after it was sent.
    Share(u32),
    /// After it answered: its caller never read the answer.
    Answered,
}

/// Every moment, in order.
fn moments() -> impl Iterator<Item = Moment> {
    (0..=SHARES).map(Moment::Share).chain(std::iter::once(Moment::Answered))
}

/// `request` sent to `server` whole, and the time it took.
fn timed(request: &Signed) -> Result<(Reply, Duration), Failure> {
    let sent = Instant::now();
    let reply = request.send()?;
    Ok((reply, sent.elapsed()))
}

/// `request`, which takes `whole`, sent to `server`, which is killed at `moment`; what the front answered is read by nobody.
fn stopped(mut server: Server<'_>, request: Signed, moment: &Moment, whole: Duration) -> Result<(), Failure> {
    match moment {
        Moment::Answered => {
            let reply = request.send()?;
            if reply.status != 200 {
                return Err(Failure::unequal("the status of the request whose answer is lost", &200, &reply));
            }
            server.kill()
        }
        Moment::Share(share) => {
            let after = whole.checked_mul(*share).and_then(|all| all.checked_div(SHARES)).ok_or_else(|| Failure::overflow("the time of the stop"))?;
            let sender = std::thread::spawn(move || request.send());
            std::thread::sleep(after);
            server.kill()?;
            // Cut off or answered, the caller acts on neither.
            let _unread = sender.join().map_err(|panicked| Failure::missing("end of the request's thread", &panicked))?;
            Ok(())
        }
    }
}

/// How a stopped creation was finished.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Finish {
    /// The same request again founded what was missing and showed the keys.
    Again,
    /// The product stood already: its unseen keys were ended and others made.
    KeysRemade,
}

/// The creation finished after a stop, as a caller that never had the keys finishes it: the same request again, then a key ordered of
/// each environment; or, when the product stands already, every key it lists ended, as nobody was shown one, and one made of each environment. The two
/// secrets.
fn finished(server: &Server<'_>, ids: &Ids, project: Uuid) -> Result<(String, String, Finish), Failure> {
    let again: Reply = server.platform("POST", PRODUCTS, Some(&ids.product_body("Notes", project, &passed_now(server, project)?)))?;
    if again.status == 200 {
        return Ok((secret(server, ids, "sandbox")?, secret(server, ids, "production")?, Finish::Again));
    }
    again.refused(409, PRODUCT_HELD, "the creation sent again when the product stands")?;
    for key in listed_keys(server, ids.product)?.0 {
        let _ended = end_key(server, ids.product, key, ids.developer)?.id("key", "an unseen key's end")?;
    }
    let made = |environment: &str| new_key(server, ids.product, ids.developer, environment)?.text("secret", "a key made after the stop");
    Ok((made("sandbox")?, made("production")?, Finish::KeysRemade))
}

/// A creation stopped at any moment is finished under the same ids: one product, one keeper, and the only keys that stand are the two its
/// owner was shown, each of which signs on its walls. The round whose answer is lost is the one where the product stands already.
#[test]
fn atomic_a_creation_stopped_midway_is_finished_with_keys_its_owner_holds() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let wall = server.platform_wall()?;
    let first = Ids::issued();
    let _started = first.start(&server, "dev@example.test", "Notes Inc")?.id("developer", "the developer started")?;
    let project = server.issued(&Environment::Live)?;
    let (_created, whole) = timed(&server.signed("POST", PRODUCTS, Some(&first.product_body("Notes", project, &passed_now(&server, project)?)))?)?;
    let _keys = (secret(&server, &first, "sandbox")?, secret(&server, &first, "production")?);
    drop(server);
    let mut products = BTreeSet::from([first.product]);
    let (mut keepers, mut stated) = (stores.units(wall, "Keeper")?.len(), stores.units(wall, "Key")?.len());
    writeln!(std::io::stdout(), "a whole creation took {whole:?}")?;
    for moment in moments() {
        let server = Server::start(&stores)?;
        let ids = Ids::issued();
        let _started = ids.start(&server, "dev@example.test", "Notes Inc")?.id("developer", "the developer started")?;
        let project = server.issued(&Environment::Live)?;
        let request = server.signed("POST", PRODUCTS, Some(&ids.product_body("Notes", project, &passed_now(&server, project)?)))?;
        stopped(server, request, &moment, whole)?;
        let server = Server::start(&stores)?;
        let left = (stores.units(wall, "Keeper")?.len().checked_sub(keepers).ok_or_else(|| Failure::overflow("the keepers left, fewer than before"))?, stores.units(wall, "Key")?.len().checked_sub(stated).ok_or_else(|| Failure::overflow("the keys left, fewer than before"))?);
        let (sandbox, production, finish) = finished(&server, &ids, project)?;
        writeln!(std::io::stdout(), "killed at {moment:?}: keepers left {}, keys left {}, finished by {finish:?}", left.0, left.1)?;
        match moment {
            Moment::Answered if finish != Finish::KeysRemade => return Err(Failure::unequal("the finish after a lost answer", &Finish::KeysRemade, &finish)),
            Moment::Answered | Moment::Share(_) => {}
        }
        let _new = products.insert(ids.product);
        let shown: BTreeSet<Uuid> = BTreeSet::from([id_of(&sandbox)?, id_of(&production)?]);
        let (standing, _ended) = listed_keys(&server, ids.product)?;
        if standing != shown {
            return Err(Failure::unequal("the standing keys, only the two shown", &shown, &standing).within(&moment));
        }
        let (_sandbox_wall, _live_wall) = (ids.sandbox(&server, project)?, ids.live(&server, project)?);
        signs(&server, &sandbox, project, "the Sandbox key after the stop")?;
        signs(&server, &production, project, "the Production key after the stop")?;
        let (want, got) = (vec![(ids.product, Listed { name: name_shown("Notes")?, project_wall: true, live_wall: true })], listed(&server, ids.organization)?);
        if got != want {
            return Err(Failure::unequal("the organization's one product with its walls", &want, &got).within(&moment));
        }
        let held = stores.units(wall, "Product")?;
        (keepers, stated) = (stores.units(wall, "Keeper")?.len(), stores.units(wall, "Key")?.len());
        if held.iter().copied().collect::<BTreeSet<Uuid>>() != products || held.len() != products.len() || keepers != products.len() {
            return Err(Failure::unequal("one product and one keeper a round", &products, &(held, keepers)).within(&moment));
        }
    }
    Ok(())
}

/// The sandbox wall's founding and the live wall's, for the walls issued by `server`: the route, the body and what it is.
fn foundings(server: &Server<'_>, ids: &Ids) -> Result<[(String, Value, &'static str); 2], Failure> {
    let (sandbox, live) = (server.issued(&Environment::Sandbox)?, server.issued(&Environment::Live)?);
    let developer = ids.developer.to_string();
    Ok([
        (format!("{PRODUCTS}/{}/members", ids.product), json!({"developer": developer, "sandbox": {"wall": sandbox.to_string()}}), "the sandbox wall"),
        (format!("{PRODUCTS}/{}/live", ids.product), json!({"developer": developer, "live": {"wall": live.to_string()}}), "the live wall"),
    ])
}

/// A sandbox wall's founding and a live wall's, each stopped at any moment, are finished by the same request, and sent once more are
/// answered the same: one sandbox, one live wall, and the keys sign on both.
#[test]
fn atomic_a_wall_stopped_midway_is_finished_by_the_same_request() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let wall = server.platform_wall()?;
    let first = Ids::issued();
    let _started = first.start(&server, "dev@example.test", "Notes Inc")?.id("developer", "the developer started")?;
    let (project, _created) = first.found(&server, "Notes")?;
    let _signed = server.seal(project, &Environment::Live)?;
    let mut wholes = Vec::new();
    for (path, body, what) in foundings(&server, &first)? {
        let (founded, whole) = timed(&server.signed("POST", &path, Some(&body))?)?;
        let _founding = founded.id("founding", what)?;
        writeln!(std::io::stdout(), "{what} took {whole:?}")?;
        wholes.push(whole);
    }
    drop(server);
    let mut sandboxes = 1_usize;
    for moment in moments() {
        let server = Server::start(&stores)?;
        let ids = Ids::issued();
        let _started = ids.start(&server, "dev@example.test", "Notes Inc")?.id("developer", "the developer started")?;
        let (project, _created) = ids.found(&server, "Notes")?;
        let (sandbox, production) = (secret(&server, &ids, "sandbox")?, secret(&server, &ids, "production")?);
        let _signed = server.seal(project, &Environment::Live)?;
        let walls = foundings(&server, &ids)?;
        let mut running = server;
        for ((path, body, what), whole) in walls.iter().zip(&wholes) {
            let request = running.signed("POST", path, Some(body))?;
            stopped(running, request, &moment, *whole)?;
            running = Server::start(&stores)?;
            let finished = running.platform("POST", path, Some(body))?;
            let founding = finished.id("founding", &format!("killed at {moment:?}: {what} finished"))?;
            let again = running.platform("POST", path, Some(body))?;
            if again.id("founding", &format!("{what} sent once more"))? != founding {
                return Err(Failure::unequal("the founding, answered again", &founding, &again).within(what).within(&moment));
            }
        }
        signs(&running, &sandbox, project, "the Sandbox key after the stop")?;
        signs(&running, &production, project, "the Production key after the stop")?;
        sandboxes = sandboxes.checked_add(1).ok_or_else(|| Failure::overflow("the count of sandboxes"))?;
        let held = stores.units(wall, "Sandbox")?.len();
        if held != sandboxes {
            return Err(Failure::unequal("the sandboxes in all", &sandboxes, &held).within(&moment));
        }
    }
    Ok(())
}
