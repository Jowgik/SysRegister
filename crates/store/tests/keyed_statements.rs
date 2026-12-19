//! The keyed read's statements, with no database: the one expression of each key stands in the statement and in the index it is read
//! by (a drift would leave the index unused and the page a scan, with no failure to show it), and a page's steps run in the order of
//! its place, from the cursor on, with each refusal by its own case. The statements against Postgres are in `keyed_read`.

use base::fact::FactType;
use base::id::{self, Uuid};
use sea_query::PostgresQueryBuilder;
use std::ops::Bound;
use store::keyed::key::Key;
use store::keyed::page::{After, Direction, Filter, Page, Place, Reach, Scalar, Segment, Sort, Step, Test, Unkeyed};
use store::table::Table;

/// The whole key as the index reads it and as a statement reads it, each over the line it reads: the same text once the line's name
/// is the table's.
#[test]
fn ssot_the_whole_key_is_one_expression_in_the_index_and_in_the_page() -> Result<(), String> {
    let index = Key::ordered_lookup().build(PostgresQueryBuilder);
    let attribute = id::issue();
    let sort = Sort::of(attribute, FactType::Amount, Direction::Rising).map_err(|why| format!("a sort refused: {why:?}"))?;
    let page = Page::of(id::issue(), "order", 10).map_err(|why| format!("a page refused: {why:?}"))?.sorted(sort.clone());
    let steps = page.steps().map_err(|why| format!("steps refused: {why:?}"))?;
    let first = steps.first().ok_or_else(|| String::from("a sorted page has no first step"))?;
    let statement = page.select(first, 10).to_string(PostgresQueryBuilder).replace("\"ordered_line\"", &format!("\"{}\"", Table::Facts.name()));
    let numbers = [FactType::Time, FactType::Amount, FactType::YesNo, FactType::Number].map(|fact_type| fact_type.number().to_string()).join(", ");
    let expression = format!("CASE WHEN (\"facts\".\"value_tag\" IN ({numbers})) THEN \"facts\".\"value_bytes\" END");
    for (what, text) in [("the index", &index), ("the page", &statement)] {
        if !text.contains(&expression) {
            return Err(format!("{what} does not read the whole key as {expression}: {text}"));
        }
    }
    Ok(())
}

/// The equal key as the index reads it and as a text test reads it.
#[test]
fn ssot_the_equal_key_is_one_expression_in_the_index_and_in_a_text_test() -> Result<(), String> {
    let index = Key::equal_lookup().build(PostgresQueryBuilder);
    let page = Page::of(id::issue(), "order", 10).map_err(|why| format!("a page refused: {why:?}"))?.filtered(Filter::of(id::issue(), Test::Words(String::from("name"))));
    let steps = page.steps().map_err(|why| format!("steps refused: {why:?}"))?;
    let first = steps.first().ok_or_else(|| String::from("a page has no first step"))?;
    let statement = page.select(first, 10).to_string(PostgresQueryBuilder);
    let expression = "MD5(\"facts\".\"value_bytes\")";
    for (what, text) in [("the index", &index), ("the page", &statement)] {
        if !text.contains(expression) {
            return Err(format!("{what} does not read the equal key as {expression}: {text}"));
        }
    }
    Ok(())
}

fn amount(direction: Direction) -> Result<(Sort, Uuid), String> {
    let attribute = id::issue();
    let sort = Sort::of(attribute, FactType::Amount, direction).map_err(|why| format!("a sort refused: {why:?}"))?;
    Ok((sort, attribute))
}

#[test]
fn correct_a_page_with_no_order_reads_the_units_by_id_from_the_cursor() -> Result<(), String> {
    let wall = id::issue();
    let first = Page::of(wall, "order", 10).map_err(|why| format!("{why:?}"))?;
    if first.steps() != Ok(vec![Step::Plain(None)]) {
        return Err(format!("a first page of no order: want one plain step, got {:?}", first.steps()));
    }
    let unit = id::issue();
    let next = first.clone().after(After::at(Place::Lacking, unit));
    if next.steps() != Ok(vec![Step::Plain(Some(unit))]) {
        return Err(format!("a page after a unit: want the plain step after it, got {:?}", next.steps()));
    }
    let held = first.after(After::at(Place::Held(Scalar::Whole(1)), unit));
    if held.steps() != Err(Unkeyed::CursorWithoutOrder) {
        return Err(format!("a cursor on a value where nothing is ordered: want CursorWithoutOrder, got {:?}", held.steps()));
    }
    Ok(())
}

#[test]
fn correct_an_ordered_page_reads_the_held_units_and_then_the_lacking_ones() -> Result<(), String> {
    let (sort, _attribute) = amount(Direction::Falling)?;
    let page = Page::of(id::issue(), "order", 10).map_err(|why| format!("{why:?}"))?.sorted(sort.clone());
    let steps = page.steps().map_err(|why| format!("{why:?}"))?;
    if steps != vec![Step::Held(sort.clone(), Segment::Other, None), Step::Held(sort.clone(), Segment::Negative, None), Step::Lacking(sort.clone(), None)] {
        return Err(format!("a first falling page: want the others, the negatives, then lacking, got {steps:?}"));
    }
    let unit = id::issue();
    let held = page.clone().after(After::at(Place::Held(Scalar::Whole(-5)), unit)).steps().map_err(|why| format!("{why:?}"))?;
    let [Step::Held(_, Segment::Negative, Some(_)), Step::Lacking(_, None)] = held.as_slice() else {
        return Err(format!("a falling page after a negative: want the negatives from the cursor then lacking from the start, got {held:?}"));
    };
    let held = page.clone().after(After::at(Place::Held(Scalar::Whole(5)), unit)).steps().map_err(|why| format!("{why:?}"))?;
    let [Step::Held(_, Segment::Other, Some(_)), Step::Held(_, Segment::Negative, None), Step::Lacking(_, None)] = held.as_slice() else {
        return Err(format!("a falling page after a positive: want the others from the cursor, all the negatives, then lacking, got {held:?}"));
    };
    let (rising, _attribute) = amount(Direction::Rising)?;
    let held = Page::of(id::issue(), "order", 10).map_err(|why| format!("{why:?}"))?.sorted(rising).after(After::at(Place::Held(Scalar::Whole(-5)), unit)).steps().map_err(|why| format!("{why:?}"))?;
    let [Step::Held(_, Segment::Negative, Some(_)), Step::Held(_, Segment::Other, None), Step::Lacking(_, None)] = held.as_slice() else {
        return Err(format!("a rising page after a negative: want the negatives from the cursor, all the others, then lacking, got {held:?}"));
    };
    let lacking = page.after(After::at(Place::Lacking, unit)).steps().map_err(|why| format!("{why:?}"))?;
    if lacking != vec![Step::Lacking(sort, Some(unit))] {
        return Err(format!("a page after a lacking unit: want lacking after it only, got {lacking:?}"));
    }
    Ok(())
}

#[test]
fn correct_a_filter_on_the_ordered_fact_leaves_no_lacking_step() -> Result<(), String> {
    let (sort, attribute) = amount(Direction::Rising)?;
    let test = Test::Whole { low: Bound::Included(0), high: Bound::Unbounded };
    let page = Page::of(id::issue(), "order", 10).map_err(|why| format!("{why:?}"))?.sorted(sort.clone()).filtered(Filter::of(attribute, test));
    let steps = page.steps().map_err(|why| format!("{why:?}"))?;
    if steps != vec![Step::Held(sort, Segment::Other, None)] {
        return Err(format!("an ordered page filtered to numbers from zero: want the others' held step only, got {steps:?}"));
    }
    let after_lacking = page.after(After::at(Place::Lacking, id::issue())).steps().map_err(|why| format!("{why:?}"))?;
    if after_lacking.is_empty() { Ok(()) } else { Err(format!("a cursor on a lacking unit where the filter needs the fact: want no step, got {after_lacking:?}")) }
}

#[test]
fn correct_a_page_is_refused_by_the_cause_that_stopped_it() -> Result<(), String> {
    if Page::of(id::issue(), "order", 0) != Err(Unkeyed::SizeNone) {
        return Err(String::from("a page of no rows: want SizeNone"));
    }
    for fact_type in [FactType::Bytes, FactType::Decimal] {
        if Sort::of(id::issue(), fact_type.clone(), Direction::Rising) != Err(Unkeyed::OrderNotKeyed) {
            return Err(format!("an order by {fact_type:?}: want OrderNotKeyed"));
        }
    }
    let (sort, _attribute) = amount(Direction::Rising)?;
    let wrong = Page::of(id::issue(), "order", 10).map_err(|why| format!("{why:?}"))?.sorted(sort.clone()).after(After::at(Place::Held(Scalar::Words(String::from("a"))), id::issue()));
    if wrong.steps() != Err(Unkeyed::CursorValueWrong) {
        return Err(format!("a text cursor on a number order: want CursorValueWrong, got {:?}", wrong.steps()));
    }
    Ok(())
}

#[test]
fn correct_a_reach_of_units_is_held_by_the_page() -> Result<(), String> {
    let units = vec![id::issue(), id::issue()];
    let page = Page::of(id::issue(), "order", 10).map_err(|why| format!("{why:?}"))?.within(Reach::Units(units.clone()));
    let steps = page.steps().map_err(|why| format!("{why:?}"))?;
    let first = steps.first().ok_or_else(|| String::from("a page has no first step"))?;
    let text = page.select(first, 10).to_string(PostgresQueryBuilder);
    for unit in &units {
        let bytes: String = unit.as_bytes().iter().map(|byte| format!("{byte:02X}")).collect();
        if !text.contains(&bytes) {
            return Err(format!("the page does not hold itself to the reached unit {unit}: {text}"));
        }
    }
    Ok(())
}
