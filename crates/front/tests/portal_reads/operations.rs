//! `GET /v1/platform/operations`: the acts of every environment over a window (defects.md row 129), each total held to what the
//! environment's own count of its acts answers, so no second count stands beside the record.

use crate::harness::{Reply, Server, Stores};
use support::failure::Failure;
use crate::{Product, started_by};
use contract::founding::Founder;
use contract::state::State;
use contract::wire::Asked;
use engine::command::{Command, Starting};
use serde_json::Value;
use std::collections::BTreeMap;

/// A window that holds every act of a test.
const WINDOW: &str = "from=2026-01-01T00:00:00Z&to=2999-12-31T23:59:59Z";

/// The number field `name` of `value`.
fn number(value: &Value, name: &str) -> Result<i64, Failure> {
    value.get(name).and_then(Value::as_i64).ok_or_else(|| Failure::missing("number", value).within(name))
}

/// The text field `name` of `value`.
fn text<'a>(value: &'a Value, name: &str) -> Result<&'a str, Failure> {
    value.get(name).and_then(Value::as_str).ok_or_else(|| Failure::missing("text", value).within(name))
}

/// The list field `name` of `value`.
fn list<'a>(value: &'a Value, name: &str) -> Result<&'a Vec<Value>, Failure> {
    value.get(name).and_then(Value::as_array).ok_or_else(|| Failure::missing("list", value).within(name))
}

/// The sum of the field `name` over `entries`.
fn sum(entries: &[Value], name: &str) -> Result<i64, Failure> {
    entries.iter().try_fold(0_i64, |total, entry| total.checked_add(number(entry, name)?).ok_or_else(|| Failure::overflow("the sum of a field").within(name)))
}

/// The answer of the operations route to `query`.
fn operations(server: &Server<'_>, query: &str) -> Result<Reply, Failure> {
    server.ordered(&format!("/v1/platform/operations?{query}"))
}

/// A product's project, live and sandbox walls are each an environment, named as such; each environment's accepted, refused and codes are
/// what its own key is answered of its acts; and the totals are their sums, by product and by code.
#[test]
fn correct_the_operations_of_every_environment_are_what_each_environment_counts_of_its_own() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let product = Product::made(&server)?;
    for (what, wall) in product.walls() {
        let (unit, acted) = started_by(&wall.first, &server, wall.wall)?;
        let _applied = acted.given(&format!("the developer's act on {what}"))?;
        let again = Starting::of_version_as(&Founder::agent_kind(wall.wall)?, unit)?
            .stating(State::Active.stated()?);
        let command = Command::new(wall.first.signer()?, String::from("starts the same unit again"), Vec::new())?.starting(again);
        wall.first.act(&server, &command)?.refused(409, "JG322", &format!("the developer's second start on {what}"))?;
    }
    let idle = Command::new(product.live.first.signer()?, String::from("names nothing to do"), Vec::new())?;
    match Command::encode(&idle) {
        Err(engine::refusal::Refusal::Trigger(trigger::refusal::Refusal::ActionNotOperation)) => {}
        other => return Err(Failure::unequal("the encoding of an act that names nothing", "ActionNotOperation", &other)),
    }
    let read = operations(&server, WINDOW)?;
    let answer = read.body("the operations")?;
    let environments = list(answer, "environments")?;
    if environments.len() != 3 || !text(answer, "next")?.is_empty() {
        return Err(Failure::unequal("the product's environments on one page", &3, answer));
    }
    for (place, (what, wall)) in ["project", "live", "sandbox"].into_iter().zip(product.walls()) {
        let shown_wall = environments.iter().find(|each| each.get("wall").and_then(Value::as_str) == Some(wall.wall.to_string().as_str())).ok_or_else(|| Failure::missing("wall among the environments", environments).within(what))?;
        let counted = wall.first.request(&server, &format!("acts/count?{WINDOW}"), Asked::Acts)?;
        let own = counted.body(&format!("{what}'s own count"))?;
        let same = ["accepted", "refused", "codes"].iter().all(|name| shown_wall.get(name) == own.get(name));
        if !same || text(shown_wall, "environment")? != place || shown_wall.get("unread") != Some(&Value::Null) {
            return Err(Failure::unequal("the environment with its own count", &(place, own), shown_wall).within(what));
        }
        let agents = list(shown_wall, "agents")?;
        if sum(agents, "accepted")? != number(shown_wall, "accepted")? || sum(agents, "refused")? != number(shown_wall, "refused")? || number(shown_wall, "agentsBeyond")? != 0 {
            return Err(Failure::unequal("the sums of its agents' acts, its own", agents, shown_wall).within(what));
        }
    }
    let (accepted, refused) = (sum(environments, "accepted")?, sum(environments, "refused")?);
    let products = list(answer, "products")?;
    if refused < 1
        || number(answer, "accepted")? != accepted
        || number(answer, "refused")? != refused
        || Some(number(answer, "total")?) != accepted.checked_add(refused)
        || sum(list(answer, "codes")?, "acts")? != refused
        || products.len() != 1
        || sum(products, "accepted")? != accepted
        || sum(products, "refused")? != refused
    {
        return Err(Failure::unequal("the totals accepted and refused, by code and by product", &(accepted, refused), answer));
    }
    Ok(())
}

/// Read one environment at a time, the pages hold each environment once with the same counts, and the pages' totals add up to the whole's.
#[test]
fn correct_the_operations_are_read_a_page_of_environments_at_a_time() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let _product = Product::made(&server)?;
    let read = operations(&server, WINDOW)?;
    let whole = read.body("the operations")?;
    let want: BTreeMap<String, &Value> = list(whole, "environments")?.iter().map(|each| Ok((String::from(text(each, "wall")?), each))).collect::<Result<_, Failure>>()?;
    let (mut total, mut pages) = (0_i64, Vec::new());
    let mut query = format!("{WINDOW}&limit=1");
    for _page in 0..=want.len() {
        let page = operations(&server, &query)?;
        let answer = page.body("a page of the operations")?;
        let held = list(answer, "environments")?;
        if held.len() != 1 {
            return Err(Failure::unequal("the environments of a page of one", &1, answer));
        }
        total = total.checked_add(number(answer, "total")?).ok_or_else(|| Failure::overflow("the total of the pages"))?;
        pages.extend(held.clone());
        let next = text(answer, "next")?;
        if next.is_empty() {
            break;
        }
        query = format!("{WINDOW}&limit=1&after={next}");
    }
    let by_wall: BTreeMap<String, &Value> = pages.iter().map(|each| Ok((String::from(text(each, "wall")?), each))).collect::<Result<_, Failure>>()?;
    if pages.len() == want.len() && by_wall == want && total == number(whole, "total")? { Ok(()) } else { Err(Failure::unequal("each environment once and the whole's total", whole, &pages)) }
}

/// The read is the portal's alone: with no proof it is refused, and so is a window left out, an end of it missing and a page that is none.
/// A window that holds no act answers every environment at zero.
#[test]
fn enforced_the_operations_are_read_on_the_portals_proof_over_a_whole_window() -> Result<(), Failure> {
    let stores = Stores::create()?;
    let server = Server::start(&stores)?;
    let _product = Product::made(&server)?;
    server.send("GET", &format!("/v1/platform/operations?{WINDOW}"), None, None)?.refused(400, "JG1513", "the operations read with no proof")?;
    for (query, code) in [("limit=1", "JG1563"), ("from=2026-01-01T00:00:00Z", "JG1563"), ("from=2026-01-02T00:00:00Z&to=2026-01-01T00:00:00Z", "JG1563"), ("agent=x", "JG1563")] {
        operations(&server, query)?.refused(400, code, &format!("the operations asked {query}"))?;
    }
    operations(&server, &format!("{WINDOW}&limit=0"))?.refused(400, "JG1564", "a page of no environment")?;
    operations(&server, &format!("{WINDOW}&after=here"))?.refused(400, "JG1565", "a page after a word")?;
    let read = operations(&server, "from=2000-01-01T00:00:00Z&to=2000-01-02T00:00:00Z")?;
    let answer = read.body("a window before any act")?;
    if number(answer, "total")? == 0 && list(answer, "environments")?.len() == 3 { Ok(()) } else { Err(Failure::unequal("the total and the environments of a window before any act", &(0, 3), answer)) }
}
