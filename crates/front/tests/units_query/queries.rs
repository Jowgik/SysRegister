//! A filter, an order, pages that cover every unit once, the latest value of a changed fact, and each refusal by its exact code.

use crate::cars::{Lot, STOCK, escaped, listed, next};
use support::failure::Failure;
use base::id::Uuid;
use contract::wire::Asked;
use serde_json::{Value, json};

/// The cars at `indexes` of the stock, by their unit ids.
fn at(units: &[Uuid], indexes: &[usize]) -> Result<Vec<String>, Failure> {
    indexes.iter().map(|index| units.get(*index).map(Uuid::to_string).ok_or_else(|| Failure::missing("car", units).within(index))).collect()
}

/// The indexes of the stock that meet `holds`, in the order started.
fn meeting(holds: impl Fn(&(i64, i64, &str)) -> bool) -> Vec<usize> {
    (0..STOCK.len()).filter(|index| STOCK.get(*index).is_some_and(&holds)).collect()
}

/// The indexes of the stock sorted by `key`, ties by position (the units were started in order, so their ids are in order).
fn sorted_by(key: impl Fn(&(i64, i64, &str)) -> i64, descending: bool) -> Vec<usize> {
    let mut indexes: Vec<usize> = (0..STOCK.len()).collect();
    indexes.sort_by_key(|index| match STOCK.get(*index) {
        Some(row) => key(row),
        None => 0,
    });
    if descending {
        indexes.reverse();
    }
    indexes
}

fn price(row: &(i64, i64, &str)) -> i64 {
    row.0
}

fn amount(value: i64) -> Value {
    json!({"type": "amount", "value": value})
}

fn text(value: &str) -> Value {
    json!({"type": "text", "value": value})
}

/// An equals filter and a range filter, alone and together, each by fact name and typed by the fact.
#[test]
fn correct_a_filter_by_equals_and_by_range_lists_only_the_units_that_meet_it() -> Result<(), Failure> {
    let (lot, units) = Lot::stocked()?;
    let red = lot.queried("Car", &lot.asking(&json!({"where": [{"fact": "color", "op": "eq", "value": text("red")}]})))?;
    let want_red = meeting(|row| row.2 == "red");
    if listed(&red)? != at(&units, &want_red)? {
        return Err(Failure::unequal("the red cars in order", &want_red, &red));
    }
    let between = lot.queried("Car", &lot.asking(&json!({"where": [{"fact": "price", "op": "between", "value": amount(3000), "to": amount(6000)}]})))?;
    let want = meeting(|row| (3000..=6000).contains(&row.0));
    if listed(&between)? != at(&units, &want)? {
        return Err(Failure::unequal("the cars from 3000 to 6000", &want, &between));
    }
    let both = lot.queried("Car", &lot.asking(&json!({"where": [{"fact": "price", "op": "gte", "value": amount(9000)}, {"fact": "color", "op": "eq", "value": text("blue")}]})))?;
    let want_both = meeting(|row| row.0 >= 9000 && row.2 == "blue");
    if listed(&both)? != at(&units, &want_both)? {
        return Err(Failure::unequal("the blue cars from 9000", &want_both, &both));
    }
    let year = lot.queried("Car", &lot.asking(&json!({"where": [{"fact": "year", "op": "lt", "value": {"type": "number", "value": 2003_i64}}]})))?;
    let want_year = meeting(|row| row.1 < 2003);
    if listed(&year)? != at(&units, &want_year)? {
        return Err(Failure::unequal("the cars before 2003", &want_year, &year));
    }
    Ok(())
}

/// An order by one fact, ascending and descending, with the unit's id as the tie.
#[test]
fn correct_an_order_by_a_fact_lists_the_units_by_its_value_either_way() -> Result<(), Failure> {
    let (lot, units) = Lot::stocked()?;
    let up = lot.queried("Car", &lot.asking(&json!({"order": {"fact": "price"}})))?;
    if listed(&up)? != at(&units, &sorted_by(price, false))? {
        return Err(Failure::unequal("the cars by price up", &sorted_by(price, false), &up));
    }
    let down = lot.queried("Car", &lot.asking(&json!({"order": {"fact": "price", "desc": true}, "limit": 3_i64})))?;
    let want: Vec<usize> = sorted_by(price, true).into_iter().take(3).collect();
    if listed(&down)? != at(&units, &want)? || next(&down)?.is_none() {
        return Err(Failure::unequal("three cars by price down and a next page", &want, &down));
    }
    let plain = lot.queried("Car", &lot.asking(&json!({})))?;
    if listed(&plain)? != units.iter().map(Uuid::to_string).collect::<Vec<String>>() || next(&plain)?.is_some() {
        return Err(Failure::unequal("every car in the order started and no next page", &units, &plain));
    }
    Ok(())
}

/// Pages of five cover the twelve cars exactly once, in the order asked, and the last page names no next.
#[test]
fn correct_pages_cover_every_unit_exactly_once() -> Result<(), Failure> {
    let (lot, units) = Lot::stocked()?;
    for (order, want) in [(json!({"fact": "price", "desc": true}), sorted_by(price, true)), (json!({"fact": "year"}), sorted_by(|row| row.1, false))] {
        let mut seen: Vec<String> = Vec::new();
        let mut after: Option<String> = None;
        for _page in 0_u8..4_u8 {
            let mut asking = json!({"order": order.clone(), "limit": 5_i64});
            if let (Some(cursor), Value::Object(parts)) = (&after, &mut asking) {
                let _earlier = parts.insert(String::from("after"), json!(cursor));
            }
            let page = lot.queried("Car", &lot.asking(&asking))?;
            seen.extend(listed(&page)?);
            after = next(&page)?;
            if after.is_none() {
                break;
            }
        }
        if seen != at(&units, &want)? || after.is_some() {
            return Err(Failure::unequal("pages of five, each car once, and a last page", &want, &seen).within(&order));
        }
    }
    Ok(())
}

/// A fact changed after the start is read by its latest value: the car moves out of and into a filter.
#[test]
fn correct_a_changed_fact_is_filtered_by_its_latest_value() -> Result<(), Failure> {
    let (lot, units) = Lot::stocked()?;
    let first = *units.first().ok_or_else(|| Failure::missing("first car", &units))?;
    let _changed = lot.changed(first, "price", &amount(99_000))?.applied("the first car's price changed")?;
    let rich = lot.queried("Car", &lot.asking(&json!({"where": [{"fact": "price", "op": "gt", "value": amount(50_000)}]})))?;
    let old = lot.queried("Car", &lot.asking(&json!({"where": [{"fact": "price", "op": "eq", "value": amount(5000)}]})))?;
    if listed(&rich)? != vec![first.to_string()] || !listed(&old)?.is_empty() {
        return Err(Failure::unequal("the changed car at its new price and none at the old", &first, &(rich, old)));
    }
    Ok(())
}

/// Each refusal by its exact code.
#[test]
fn correct_a_query_the_kind_cannot_answer_is_refused_by_its_own_code() -> Result<(), Failure> {
    let (lot, _units) = Lot::stocked()?;
    let refused = |rest: &Value, status: u16, code: &str, what: &str| lot.queried("Car", &lot.asking(rest))?.refused(status, code, what);
    refused(&json!({"where": [{"fact": "wheels", "op": "eq", "value": {"type": "number", "value": 2_i64}}]}), 400, "JG1561", "a fact the kind lacks")?;
    refused(&json!({"order": {"fact": "wheels"}}), 400, "JG1561", "an order by a fact the kind lacks")?;
    refused(&json!({"where": [{"fact": "owner", "op": "eq", "value": text("sara")}]}), 400, "JG1562", "a filter over a sensitive fact")?;
    refused(&json!({"order": {"fact": "owner"}}), 400, "JG1562", "an order by a sensitive fact")?;
    refused(&json!({"where": [{"fact": "price", "op": "eq", "value": text("cheap")}]}), 400, "JG1563", "a text value for an amount")?;
    refused(&json!({"where": [{"fact": "color", "op": "lt", "value": text("red")}]}), 400, "JG1563", "a range over text")?;
    refused(&json!({"where": [{"fact": "price", "op": "between", "value": amount(1)}]}), 400, "JG1563", "a between with no end")?;
    refused(&json!({"limit": 0_i64}), 400, "JG1564", "a limit below 1")?;
    refused(&json!({"limit": 101_i64}), 400, "JG1564", "a limit above 100")?;
    refused(&json!({"after": "bm90IGEgY3Vyc29y"}), 400, "JG1565", "a cursor this read did not make")?;
    refused(&json!({"where": [{"fact": "colour", "op": "eq", "value": text("red")}]}), 400, "JG1550", "a name no declaration holds")?;
    lot.queried("Thing", &lot.asking(&json!({})))?.refused(404, "JG1529", "a kind the wall holds none of")
}

/// A read signed for another query, or for the kind's plain list, is no read of this query.
#[test]
fn enforced_a_query_is_read_only_under_the_proof_of_its_own_text() -> Result<(), Failure> {
    let (lot, _units) = Lot::stocked()?;
    let signed = lot.asking(&json!({"limit": 1_i64})).to_string();
    let proof = lot.sandbox.proof_json(Asked::Query.listing(lot.sandbox.wall, &[String::from("Car"), signed])?)?;
    let sent = lot.asking(&json!({"limit": 2_i64})).to_string();
    lot.server.send("GET", &format!("/v1/walls/{}/units?kind=Car&query={}", lot.sandbox.wall, escaped(&sent)), Some(&proof), None)?.refused(403, "JG411", "a query changed after it was signed")?;
    let forged = lot.sandbox.forged_json(Asked::Query.listing(lot.sandbox.wall, &[String::from("Car"), sent.clone()])?)?;
    lot.server.send("GET", &format!("/v1/walls/{}/units?kind=Car&query={}", lot.sandbox.wall, escaped(&sent)), Some(&forged), None)?.refused(403, "JG411", "a query signed by another secret")?;
    let by_kind = lot.sandbox.proof_json(Asked::Units.named(lot.sandbox.wall, "Car")?)?;
    lot.server.send("GET", &format!("/v1/walls/{}/units?kind=Car&query={}", lot.sandbox.wall, escaped(&sent)), Some(&by_kind), None)?.refused(403, "JG411", "a read of the kind's plain list used as a query")
}
