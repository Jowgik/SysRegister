//! What several engine test folders held as identical copies, held once here (the test-code audit, class 2): each item is the
//! text every copy had, made public, and each folder re-exports it.

use base::fact::FactValue;
use base::id::Uuid;
use base::time;
use engine::cause::Cause;
use engine::command::FactAsk;
use engine::command::Starting;
use engine::outcome::Outcome;
use record::fact::Stance;
use record::refusal::Refusal as RecordRefusal;
use sea_query::Expr;
use store::stored::Cell;

pub const BUYER: &str = "buyer";

/// A time far after any check (the year 2100): a node that states it is not due.
pub const FAR: i64 = 4_102_444_800_000_000;

/// The format a text declaration takes: letters.
pub fn letter() -> Result<std::collections::BTreeSet<engine::declaration::fact::Class>, String> {
    engine::declaration::format::of([engine::declaration::fact::Class::Letter]).map_err(|r| format!("a format refused: {r:?}"))
}

/// The number of the number fact type.
pub const NUMBER: i64 = 6;

/// One second, and two, three and four, in microseconds.
pub const SECOND: i64 = 1_000_000;

pub const STOCK: i64 = 1_000;

/// The numbers of the fact types a declaration names: text and yes/no.
pub const TEXT: i64 = 4;

pub fn at(micros: i64) -> Result<i64, String> {
    time::parse(micros).map_err(|r| format!("a time refused: {r:?}"))
}

pub fn id_is(id: Uuid) -> sea_query::SimpleExpr {
    Expr::val(Cell::Id(id).value())
}

/// The refusal of the individual wall for a unit.
pub fn not_yours() -> Cause {
    Cause::of_record(RecordRefusal::UnitNotYours)
}

pub fn number(attribute: Uuid, held: i64) -> FactAsk {
    FactAsk::new(attribute, FactValue::number(held), Stance::Assert)
}

pub fn order(orders: &[Starting], at: usize) -> Result<Uuid, String> {
    orders.get(at).map(Starting::unit).ok_or_else(|| format!("no order {at}"))
}

pub fn outcome_name(outcome: &Outcome) -> &'static str {
    match outcome {
        Outcome::Applied(_) => "applied",
        Outcome::Refused(_) => "refused",
        Outcome::Repeated(_) => "repeated",
        Outcome::Unproven(_) => "unproven",
    }
}

pub fn plus(a: i64, b: i64) -> Result<i64, String> {
    a.checked_add(b).ok_or_else(|| format!("{a} and {b} do not add"))
}


/// The operand of a rule that reads the unit's decimal fact of `attribute`.
#[must_use]
pub const fn fact_of(attribute: Uuid) -> operators::rule::Operand {
    operators::rule::Operand::Fact { holder: operators::rule::Holder::Unit, attribute, fact_type: base::fact::FactType::Decimal }
}

/// The name of the kind every node of the attack and bars tests is begun under.
pub const NODE: &str = "node";

/// The kind a node of those tests is begun under: the one name and its first version.
pub fn node_under() -> Result<record::start::Under, String> {
    record::start::Under::of(NODE, 1).map_err(crate::outcome::shown)
}

/// The fact that puts a node in its kind's one state, "open", by the agent state attribute.
pub fn node_open() -> Result<node::fact::Ask, String> {
    Ok(node::fact::Ask::Fact { attribute: crate::world::AGENT_STATE, value: FactValue::text(base::text::parse("open").map_err(crate::outcome::shown)?).map_err(crate::outcome::shown)? })
}

/// The facts an act states, `stated` in order, made through the one public door of a stated list: its bytes as the codec writes
/// them (a count, then each attribute and value), read back by `ActFacts::take`, so each fact is added by `ActFacts::with`.
///
/// # Errors
/// The codec's refusal of the bytes, shown.
pub fn act_facts<'v>(stated: impl IntoIterator<Item = (Uuid, &'v FactValue)>) -> Result<engine::command::ActFacts, String> {
    use base::codec::{Part, Put};
    let stated: Vec<(Uuid, &FactValue)> = stated.into_iter().collect();
    let mut bytes = Vec::new();
    bytes.count(stated.len());
    for (attribute, value) in stated {
        bytes.id(attribute);
        value.put(&mut bytes);
    }
    engine::command::ActFacts::take(&mut bytes.as_slice()).map_err(crate::outcome::shown)
}
