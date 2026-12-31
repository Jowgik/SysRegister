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
use support::failure::Failure;

/// The whole key as the index reads it and as a statement reads it, each over the line it reads: the same text once the line's name
/// is the table's.
#[test]
fn ssot_the_whole_key_is_one_expression_in_the_index_and_in_the_page() -> Result<(), Failure> {
    let index = Key::ordered_lookup().build(PostgresQueryBuilder);
    let attribute = id::issue();
    let sort = Sort::of(attribute, &FactType::Amount, Direction::Rising).map_err(|unkeyed| Failure::missing("order", &unkeyed))?;
    let page = Page::of(id::issue(), "order", 10).map_err(|unkeyed| Failure::missing("page", &unkeyed))?.sorted(sort.clone());
    let steps = page.steps().map_err(|unkeyed| Failure::missing("steps of the page", &unkeyed))?;
    let first = steps.first().ok_or_else(|| Failure::missing("first step", &steps))?;
    let statement = page.select(first, 10).to_string(PostgresQueryBuilder).replace("\"ordered_line\"", &format!("\"{}\"", Table::Facts.name()));
    let numbers = [FactType::Time, FactType::Amount, FactType::YesNo, FactType::Number].map(|fact_type| fact_type.number().to_string()).join(", ");
    let expression = format!("CASE WHEN (\"facts\".\"value_tag\" IN ({numbers})) THEN \"facts\".\"value_bytes\" END");
    for (what, text) in [("the index", &index), ("the page", &statement)] {
        if !text.contains(&expression) {
            return Err(Failure::missing("expression of the whole key", &(&expression, text)).within(what));
        }
    }
    Ok(())
}

/// The equal key as the index reads it and as a text test reads it.
#[test]
fn ssot_the_equal_key_is_one_expression_in_the_index_and_in_a_text_test() -> Result<(), Failure> {
    let index = Key::equal_lookup().build(PostgresQueryBuilder);
    let page = Page::of(id::issue(), "order", 10).map_err(|unkeyed| Failure::missing("page", &unkeyed))?.filtered(Filter::of(id::issue(), Test::Words(String::from("name"))));
    let steps = page.steps().map_err(|unkeyed| Failure::missing("steps of the page", &unkeyed))?;
    let first = steps.first().ok_or_else(|| Failure::missing("first step", &steps))?;
    let statement = page.select(first, 10).to_string(PostgresQueryBuilder);
    let expression = "MD5(\"facts\".\"value_bytes\")";
    for (what, text) in [("the index", &index), ("the page", &statement)] {
        if !text.contains(expression) {
            return Err(Failure::missing("expression of the equal key", &(expression, text)).within(what));
        }
    }
    Ok(())
}

fn amount(direction: Direction) -> Result<(Sort, Uuid), Failure> {
    let attribute = id::issue();
    let sort = Sort::of(attribute, &FactType::Amount, direction).map_err(|unkeyed| Failure::missing("order", &unkeyed))?;
    Ok((sort, attribute))
}

#[test]
fn correct_a_page_with_no_order_reads_the_units_by_id_from_the_cursor() -> Result<(), Failure> {
    let wall = id::issue();
    let first = Page::of(wall, "order", 10).map_err(|unkeyed| Failure::missing("page", &unkeyed))?;
    if first.steps() != Ok(vec![Step::Plain(None)]) {
        return Err(Failure::unequal("the steps of a first page of no order", &[Step::Plain(None)], &first.steps()));
    }
    let unit = id::issue();
    let next = first.clone().after(After::at(Place::Lacking, unit));
    if next.steps() != Ok(vec![Step::Plain(Some(unit))]) {
        return Err(Failure::unequal("the steps of a page after a unit", &[Step::Plain(Some(unit))], &next.steps()));
    }
    let held = first.after(After::at(Place::Held(Scalar::Whole(1)), unit));
    if held.steps() != Err(Unkeyed::CursorWithoutOrder) {
        return Err(Failure::unequal("the refusal of a cursor on a value where nothing is ordered", &Unkeyed::CursorWithoutOrder, &held.steps()));
    }
    Ok(())
}

#[test]
fn correct_an_ordered_page_reads_the_held_units_and_then_the_lacking_ones() -> Result<(), Failure> {
    let (sort, _attribute) = amount(Direction::Falling)?;
    let page = Page::of(id::issue(), "order", 10).map_err(|unkeyed| Failure::missing("page", &unkeyed))?.sorted(sort.clone());
    let steps = page.steps().map_err(|unkeyed| Failure::missing("steps of the page", &unkeyed))?;
    if steps != vec![Step::Held(sort.clone(), Segment::Other, None), Step::Held(sort.clone(), Segment::Negative, None), Step::Lacking(sort.clone(), None)] {
        return Err(Failure::unequal("the steps of a first falling page", "the others, the negatives, then lacking", &steps));
    }
    let unit = id::issue();
    let held = page.clone().after(After::at(Place::Held(Scalar::Whole(-5)), unit)).steps().map_err(|unkeyed| Failure::missing("steps of the page", &unkeyed))?;
    let [Step::Held(_, Segment::Negative, Some(_)), Step::Lacking(_, None)] = held.as_slice() else {
        return Err(Failure::unequal("the steps of a falling page after a negative", "the negatives from the cursor, then lacking from the start", &held));
    };
    let held = page.clone().after(After::at(Place::Held(Scalar::Whole(5)), unit)).steps().map_err(|unkeyed| Failure::missing("steps of the page", &unkeyed))?;
    let [Step::Held(_, Segment::Other, Some(_)), Step::Held(_, Segment::Negative, None), Step::Lacking(_, None)] = held.as_slice() else {
        return Err(Failure::unequal("the steps of a falling page after a positive", "the others from the cursor, all the negatives, then lacking", &held));
    };
    let (rising, _attribute) = amount(Direction::Rising)?;
    let held = Page::of(id::issue(), "order", 10).map_err(|unkeyed| Failure::missing("page", &unkeyed))?.sorted(rising).after(After::at(Place::Held(Scalar::Whole(-5)), unit)).steps().map_err(|unkeyed| Failure::missing("steps of the page", &unkeyed))?;
    let [Step::Held(_, Segment::Negative, Some(_)), Step::Held(_, Segment::Other, None), Step::Lacking(_, None)] = held.as_slice() else {
        return Err(Failure::unequal("the steps of a rising page after a negative", "the negatives from the cursor, all the others, then lacking", &held));
    };
    let lacking = page.after(After::at(Place::Lacking, unit)).steps().map_err(|unkeyed| Failure::missing("steps of the page", &unkeyed))?;
    if lacking != vec![Step::Lacking(sort, Some(unit))] {
        return Err(Failure::unequal("the steps of a page after a lacking unit", "lacking after it only", &lacking));
    }
    Ok(())
}

#[test]
fn correct_a_filter_on_the_ordered_fact_leaves_no_lacking_step() -> Result<(), Failure> {
    let (sort, attribute) = amount(Direction::Rising)?;
    let test = Test::Whole { low: Bound::Included(0), high: Bound::Unbounded };
    let page = Page::of(id::issue(), "order", 10).map_err(|unkeyed| Failure::missing("page", &unkeyed))?.sorted(sort.clone()).filtered(Filter::of(attribute, test));
    let steps = page.steps().map_err(|unkeyed| Failure::missing("steps of the page", &unkeyed))?;
    if steps != vec![Step::Held(sort, Segment::Other, None)] {
        return Err(Failure::unequal("the steps of an ordered page filtered to numbers from zero", "the held step of the others only", &steps));
    }
    let after_lacking = page.after(After::at(Place::Lacking, id::issue())).steps().map_err(|unkeyed| Failure::missing("steps of the page", &unkeyed))?;
    if after_lacking.is_empty() { Ok(()) } else { Err(Failure::unequal("the steps after a lacking unit where the filter needs the fact", &Vec::<Step>::new(), &after_lacking)) }
}

#[test]
fn correct_a_page_is_refused_by_the_cause_that_stopped_it() -> Result<(), Failure> {
    if Page::of(id::issue(), "order", 0) != Err(Unkeyed::SizeNone) {
        return Err(Failure::missing("refusal of a page of no rows", &Unkeyed::SizeNone));
    }
    for fact_type in [FactType::Bytes, FactType::Decimal] {
        if Sort::of(id::issue(), &fact_type, Direction::Rising) != Err(Unkeyed::OrderNotKeyed) {
            return Err(Failure::missing("refusal of an order by this type", &Unkeyed::OrderNotKeyed).within(&fact_type));
        }
    }
    let (sort, _attribute) = amount(Direction::Rising)?;
    let wrong = Page::of(id::issue(), "order", 10).map_err(|unkeyed| Failure::missing("page", &unkeyed))?.sorted(sort.clone()).after(After::at(Place::Held(Scalar::Words(String::from("a"))), id::issue()));
    if wrong.steps() != Err(Unkeyed::CursorValueWrong) {
        return Err(Failure::unequal("the refusal of a text cursor on a number order", &Unkeyed::CursorValueWrong, &wrong.steps()));
    }
    Ok(())
}

#[test]
fn correct_a_reach_of_units_is_held_by_the_page() -> Result<(), Failure> {
    let units = vec![id::issue(), id::issue()];
    let page = Page::of(id::issue(), "order", 10).map_err(|unkeyed| Failure::missing("page", &unkeyed))?.within(Reach::Units(units.clone()));
    let steps = page.steps().map_err(|unkeyed| Failure::missing("steps of the page", &unkeyed))?;
    let first = steps.first().ok_or_else(|| Failure::missing("first step", &steps))?;
    let text = page.select(first, 10).to_string(PostgresQueryBuilder);
    for unit in &units {
        let bytes = unit.simple().to_string().to_uppercase();
        if !text.contains(&bytes) {
            return Err(Failure::missing("reached unit in the page's statement", &(unit, &text)));
        }
    }
    Ok(())
}
