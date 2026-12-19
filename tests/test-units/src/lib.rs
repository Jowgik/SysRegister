//! The test units, read from their one home, the table of `docs/design/test-units.md` (founder-rulings.md#fact-and-unit: "check
//! parts hisaab, yardik and loopency for kinds. list around 100 and test"). A row is a test unit: its name, where it came from,
//! its facts with their value types, its measures, whether it may owe and hold, and the acts it meets at. The table is read by
//! exact strings, no pattern (ban 4); a row the reader cannot read is a refusal naming the row, never skipped.

pub mod wall;

use base::fact::FactType;

/// The doc that holds the list.
pub const LIST: &str = include_str!("../../../docs/design/test-units.md");

/// One fact a test unit states: an attribute and its value type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactSpec {
    /// The attribute's name in the list.
    pub attribute: String,
    /// The value type.
    pub tag: FactType,
}

/// What a row of the list is (the `Is` column).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Is {
    /// One unit: the only kind that is started as a test unit.
    Unit,
    /// Two or more units.
    Block,
    /// A trigger, action and transaction at a node.
    Act,
    /// A fact of other units.
    Fact,
}

/// One test unit of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestUnit {
    /// Its number in the list.
    pub number: u32,
    /// Its name.
    pub name: String,
    /// The product and file it came from.
    pub from: String,
    /// The facts it states.
    pub facts: Vec<FactSpec>,
    /// The measures it holds value in; empty for `none`.
    pub measures: Vec<String>,
    /// Whether it may go below zero.
    pub owe: bool,
    /// Whether it may go above zero.
    pub hold: bool,
    /// The acts whose nodes it meets at.
    pub meets: Vec<String>,
    /// What the row is; only a `Unit` row is started.
    pub is: Is,
}

fn tag(name: &str) -> Result<FactType, String> {
    match name {
        "time" => Ok(FactType::Time),
        "amount" => Ok(FactType::Amount),
        "flag" => Ok(FactType::YesNo),
        "text" => Ok(FactType::Text),
        "bytes" => Ok(FactType::Bytes),
        "number" => Ok(FactType::Number),
        other => Err(format!("no value type is named {other:?}")),
    }
}

fn is(cell: &str) -> Result<Is, String> {
    match cell.trim_matches('`') {
        "unit" => Ok(Is::Unit),
        "block" => Ok(Is::Block),
        "act" => Ok(Is::Act),
        "fact" => Ok(Is::Fact),
        other => Err(format!("{other:?} is none of unit, block, act, fact")),
    }
}

fn yes(cell: &str) -> Result<bool, String> {
    match cell {
        "yes" => Ok(true),
        "no" => Ok(false),
        other => Err(format!("{other:?} is neither yes nor no")),
    }
}

fn listed(cell: &str, separator: &str) -> Vec<String> {
    cell.split(separator).map(str::trim).map(String::from).collect()
}

fn facts(cell: &str) -> Result<Vec<FactSpec>, String> {
    let mut specs = Vec::new();
    for fact in cell.split("; ") {
        let (attribute, value) = fact.split_once(": ").ok_or_else(|| format!("the fact {fact:?} has no \": \""))?;
        specs.push(FactSpec { attribute: String::from(attribute.trim()), tag: tag(value.trim())? });
    }
    Ok(specs)
}

fn measures(cell: &str) -> Vec<String> {
    if cell == "none" { Vec::new() } else { listed(cell, "; ") }
}

/// The test unit a row of the table holds, or `None` for a line that is no numbered row (a header, a rule, prose).
///
/// # Errors
/// The cell that cannot be read, named with the row.
fn row(line: &str) -> Result<Option<TestUnit>, String> {
    let mut cells = line.split('|').map(str::trim).skip(1);
    let Some(first) = cells.next() else { return Ok(None) };
    let Ok(number) = first.parse::<u32>() else { return Ok(None) };
    let mut next = |what: &str| cells.next().ok_or_else(|| format!("row {number} has no {what} cell"));
    let name = String::from(next("unit")?);
    let from = String::from(next("from")?);
    let facts = facts(next("facts")?).map_err(|failure| format!("row {number}: {failure}"))?;
    let measures = measures(next("measures")?);
    let owe = yes(next("owe")?).map_err(|failure| format!("row {number}: {failure}"))?;
    let hold = yes(next("hold")?).map_err(|failure| format!("row {number}: {failure}"))?;
    let meets = listed(next("meets at")?, ", ");
    let is = is(next("is")?).map_err(|failure| format!("row {number}: {failure}"))?;
    Ok(Some(TestUnit { number, name, from, facts, measures, owe, hold, meets, is }))
}

/// Every test unit of the list, in its order.
///
/// # Errors
/// The first row the reader cannot read.
pub fn test_units() -> Result<Vec<TestUnit>, String> {
    let mut units = Vec::new();
    for line in LIST.lines().filter(|line| line.starts_with("| ")) {
        if let Some(unit) = row(line)? {
            units.push(unit);
        }
    }
    Ok(units)
}

/// The rows marked `unit`: the test units that are started.
///
/// # Errors
/// The first row the reader cannot read.
pub fn started_units() -> Result<Vec<TestUnit>, String> {
    Ok(test_units()?.into_iter().filter(|unit| unit.is == Is::Unit).collect())
}
