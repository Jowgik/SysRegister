//! A developer started on a product's engine under the ids the platform wall issued: held and read back, sent again, a start stopped
//! midway and finished, two at once, other account or name refused, and half a body refused at the parser.

use crate::harness::{Reply, Server, Signed, Stores};
use crate::made::{DEVELOPER, Ids, PRODUCTS};
use base::id::{self, Uuid};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::time::Duration;

/// A carried start with one id, none or the same id twice.
const NOT_TWO: &str = "JG1571";

/// Ids held by another account, another name or another unit.
const TAKEN: &str = "JG1574";

/// The platform wall holds exactly these developers and organizations, and this many membership nodes.
fn holds(stores: &Stores, wall: Uuid, developers: &[Uuid], organizations: &[Uuid], nodes: usize, what: &str) -> Result<(), String> {
    let sorted = |ids: &[Uuid]| {
        let mut each = ids.to_vec();
        each.sort();
        each
    };
    let (held_developers, held_organizations, held_nodes) = (stores.units(wall, "Developer")?, stores.units(wall, "Organization")?, stores.nodes(wall)?);
    if held_developers == sorted(developers) && held_organizations == sorted(organizations) && held_nodes == nodes {
        Ok(())
    } else {
        Err(format!("{what}: want developers {developers:?}, organizations {organizations:?}, {nodes} nodes; got {held_developers:?}, {held_organizations:?}, {held_nodes} nodes"))
    }
}

/// The three ids a started developer's answer holds.
fn answered(reply: &Reply, what: &str) -> Result<(Uuid, Uuid, Uuid), String> {
    Ok((reply.id("developer", what)?, reply.id("organization", what)?, reply.id("membership", what)?))
}

/// Without `carried` the ids are issued here, as before: three ids, none carried, the platform wall holding one of each.
#[test]
fn correct_ids_are_issued_here_as_before() -> Result<(), String> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let wall = server.platform_wall()?;
    let started = server.platform("POST", DEVELOPER, Some(&json!({"account": "dev@example.test", "organization": "Notes Inc"})))?;
    let (developer, organization, membership) = answered(&started, "the developer started")?;
    if developer == organization || developer == membership || organization == membership {
        return Err(format!("want three ids, got {started:?}"));
    }
    holds(&stores, wall, &[developer], &[organization], 1, "the issued start")
}

/// The carried ids are the ids the platform wall holds the developer and the organization under, answered as given.
#[test]
fn correct_carried_ids_are_held_and_read_back() -> Result<(), String> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let wall = server.platform_wall()?;
    let ids = Ids::issued();
    let started = ids.start(&server, "dev@example.test", "Notes Inc")?;
    let (developer, organization, _membership) = answered(&started, "the developer started")?;
    if (developer, organization) != (ids.developer, ids.organization) {
        return Err(format!("want the carried ids {ids:?}, got {started:?}"));
    }
    holds(&stores, wall, &[ids.developer], &[ids.organization], 1, "the carried start")?;
    // The developer is started for the platform: a product of their organization is recorded with their id.
    let recorded = server.platform("POST", PRODUCTS, Some(&json!({"developer": ids.developer.to_string(), "organization": ids.organization.to_string(), "name": "Notes"})))?;
    recorded.id("product", "a product recorded for the carried developer").map(|_product| ())
}

/// A developer sent again with the same ids answers the same ids, and the platform wall holds one developer, one organization and one node.
#[test]
fn correct_the_same_carried_ids_sent_again_answer_the_same() -> Result<(), String> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let wall = server.platform_wall()?;
    let ids = Ids::issued();
    let first = answered(&ids.start(&server, "dev@example.test", "Notes Inc")?, "the first start")?;
    let second = answered(&ids.start(&server, "dev@example.test", "Notes Inc")?, "the second start")?;
    if first != second {
        return Err(format!("want the same ids answered, got {first:?} then {second:?}"));
    }
    holds(&stores, wall, &[ids.developer], &[ids.organization], 1, "the start sent twice")
}

/// The milliseconds after a start is sent that the front is killed, from before it is read to after it is applied.
const KILLED_AFTER: [u64; 10] = [0, 2, 4, 7, 10, 14, 19, 25, 33, 45];

/// How many units of the kind `kind` the platform wall holds under `unit`: none or one.
fn held_once(stores: &Stores, wall: Uuid, kind: &str, unit: Uuid) -> Result<usize, String> {
    Ok(stores.units(wall, kind)?.iter().filter(|held| **held == unit).count())
}

/// A start stopped by a crash of the front, wherever it stopped, is finished by the same ids sent again: the answer is the ids, and the
/// platform wall then holds this developer once, this organization once and one more node. Each round kills a front at a later moment
/// of one start and reads the rows before it is finished; the rows the stops left are printed.
#[test]
fn atomic_a_start_stopped_midway_is_finished_by_the_same_ids() -> Result<(), String> {
    let stores = Stores::create()?;
    let mut finished = 0_usize;
    let mut left = Vec::new();
    for after in KILLED_AFTER {
        let mut server = Server::start(&stores)?;
        let wall = server.platform_wall()?;
        let ids = Ids::issued();
        let request = server.signed("POST", DEVELOPER, Some(&ids.developer_body("dev@example.test", "Notes Inc")))?;
        let sender = std::thread::spawn(move || request.send());
        std::thread::sleep(Duration::from_millis(after));
        server.kill()?;
        let _outcome = sender.join().map_err(|_panicked| String::from("the request's thread panicked"))?;
        drop(server);
        let server = Server::start(&stores)?;
        let (developers, organizations, nodes) = (held_once(&stores, wall, "Developer", ids.developer)?, held_once(&stores, wall, "Organization", ids.organization)?, stores.nodes(wall)?);
        left.push(format!("killed after {after} ms: developer {developers}, nodes {nodes} of {finished} finished, organization {organizations}"));
        let done = ids.start(&server, "dev@example.test", "Notes Inc")?;
        let (developer, organization, _membership) = answered(&done, "the start finished")?;
        if (developer, organization) != (ids.developer, ids.organization) {
            return Err(format!("killed after {after} ms: want the carried ids {ids:?}, got {done:?}"));
        }
        finished = finished.checked_add(1).ok_or_else(|| String::from("the count overflowed"))?;
        let (held, owned, nodes) = (held_once(&stores, wall, "Developer", ids.developer)?, held_once(&stores, wall, "Organization", ids.organization)?, stores.nodes(wall)?);
        if held != 1 || owned != 1 || nodes != finished {
            return Err(format!("killed after {after} ms: want one developer, one organization and {finished} nodes in all, got {held}, {owned}, {nodes}"));
        }
    }
    println!("the rows each stop left before the start was finished:\n{}", left.join("\n"));
    Ok(())
}

/// Four requests for the same carried ids at once leave one developer, one organization and one membership node, each answered the same ids.
#[test]
fn concurrent_requests_for_the_same_carried_ids_leave_one_of_each() -> Result<(), String> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let wall = server.platform_wall()?;
    let ids = Ids::issued();
    let mut requests: Vec<Signed> = Vec::new();
    for _each in 0..4 {
        requests.push(server.signed("POST", DEVELOPER, Some(&ids.developer_body("dev@example.test", "Notes Inc")))?);
    }
    let replies: Vec<Reply> = std::thread::scope(|scope| {
        let handles: Vec<_> = requests.iter().map(|request| scope.spawn(|| request.send())).collect();
        handles.into_iter().map(|handle| handle.join().map_err(|_panicked| String::from("a request's thread panicked")).and_then(|reply| reply)).collect::<Result<Vec<Reply>, String>>()
    })?;
    let mut nodes = BTreeSet::new();
    for reply in &replies {
        let (developer, organization, membership) = answered(reply, "a concurrent start")?;
        if (developer, organization) != (ids.developer, ids.organization) {
            return Err(format!("want the carried ids {ids:?}, got {reply:?}"));
        }
        let _new = nodes.insert(membership);
    }
    if nodes.len() != 1 {
        return Err(format!("want one membership node answered, got {nodes:?}"));
    }
    holds(&stores, wall, &[ids.developer], &[ids.organization], 1, "four starts at once")
}

/// The same ids with another account, another organization name, another organization id or the id of another unit are refused, and
/// nothing is overwritten: the platform wall holds what the first start made, and the first start sent again still answers.
#[test]
fn enforced_carried_ids_held_by_another_account_or_name_are_refused() -> Result<(), String> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let wall = server.platform_wall()?;
    let ids = Ids::issued();
    let first = answered(&ids.start(&server, "dev@example.test", "Notes Inc")?, "the first start")?;
    ids.start(&server, "dev@example.test", "Other Inc")?.refused(409, TAKEN, "the same ids with another organization name")?;
    ids.start(&server, "other@example.test", "Notes Inc")?.refused(409, TAKEN, "the same ids with another account")?;
    let other_organization = Ids { organization: id::issue(), ..ids };
    other_organization.start(&server, "dev@example.test", "Notes Inc")?.refused(409, TAKEN, "the developer's id with another organization's id")?;
    let other_developer = Ids { developer: id::issue(), ..ids };
    other_developer.start(&server, "dev@example.test", "Notes Inc")?.refused(409, TAKEN, "the organization's id with another developer's id")?;
    // A product recorded under its own issued id holds that id: a developer cannot be started under it.
    let recorded = server.platform("POST", PRODUCTS, Some(&json!({"developer": ids.developer.to_string(), "organization": ids.organization.to_string(), "name": "Notes"})))?;
    let product = recorded.id("product", "a product recorded")?;
    Ids { developer: product, organization: id::issue(), product }.start(&server, "dev@example.test", "Notes Inc")?.refused(409, TAKEN, "a developer's id that is a product's")?;
    holds(&stores, wall, &[ids.developer], &[ids.organization], 1, "after the refusals")?;
    let again = answered(&ids.start(&server, "dev@example.test", "Notes Inc")?, "the first start sent again")?;
    if again == first {
        Ok(())
    } else {
        Err(format!("want {first:?}, got {again:?}"))
    }
}

/// Half a body is refused at the parser, JG1571 with status 400, and starts nothing.
#[test]
fn enforced_half_a_carried_body_is_refused_at_the_parser() -> Result<(), String> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let wall = server.platform_wall()?;
    let one = id::issue().to_string();
    let bodies: [(&str, Value); 4] = [
        ("a developer's id and no organization's", json!({"developer": one})),
        ("an organization's id and no developer's", json!({"organization": one})),
        ("a carried with no id", json!({})),
        ("the same id twice", json!({"developer": one, "organization": one})),
    ];
    for (what, carried) in bodies {
        let sent = server.platform("POST", DEVELOPER, Some(&json!({"account": "dev@example.test", "organization": "Notes Inc", "carried": carried})))?;
        sent.refused(400, NOT_TWO, what)?;
    }
    holds(&stores, wall, &[], &[], 0, "after the half bodies")
}
