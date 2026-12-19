//! A trigger's facts and its one version (founder-rulings.md#atoms-and-units, 2026-11-12: "state and facts are also
//! required."; "everything must be typed sealed and hased."; #trigger-and-action: "a trigger has stops after it initiate the
//! change"; #what-jowgik-is: "any change of that record is append only."). Each check names its bar and wants the exact
//! refusal beside a good case. Written before it was run; no check is changed to pass.

use store::stored::Reads;
use engine::declaration::fact::{CheckedFact, FactDeclaration, StatedLimits};
use base::fact::FactValue;
use sea_query::PostgresQueryBuilder;
use store::trigger::fact::Column as FactColumn;
use trigger::claim::{Claim, Named};
use base::fact::Fact;
use trigger::fact::Row as FactRow;
use trigger::key::{HeldKey, KeyEnd, KeyNamed, KeySet, OriginKey};
use trigger::refusal::Refusal;
use trigger::{Proven, Trigger};
use base::id::{self, Uuid};
use base::leaf::{Domain, Field};
use store::stored::{Cell, Stored};
use base::time;
use support::row::want;


fn good<T, R: std::fmt::Debug>(what: &str, got: Result<T, R>) -> Result<T, String> {
    got.map_err(|r| format!("{what}: refused {r:?}"))
}

fn at(micros: i64) -> Result<i64, String> {
    good("a time", time::parse(micros))
}

/// One signed claim and the keys that prove it: the same claim, proven with other facts, is the same trigger otherwise.
struct Signed {
    received: trigger::claim::Received,
    keys: KeySet,
    tx: Uuid,
}

impl Signed {
    fn new() -> Result<Self, String> {
        let (origin, key_id, agent) = (id::issue(), id::issue(), id::issue());
        let key = || good("a key", OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => key_id, KeyNamed::Agent => agent }, &[7; 32]));
        let payload = good("a payload", Domain::Action.leaf(&[Field::Text("pay 5".into())]))?;
        let wall = id::issue();
        let claim = good("a claim", Claim::new(&key()?, |named| match named { Named::Wall => wall, Named::Id | Named::Action => id::issue(), Named::Agent => agent }, payload, trigger::claim::Custom::Absent))?;
        Ok(Self { received: good("signing", claim.sign(&key()?))?, keys: good("a key set", fixture::keys::keys(wall, &[good("a held key", HeldKey::new(key()?.public(), at(1)?, KeyEnd::Open))?]))?, tx: id::issue() })
    }

    fn proven(&self, facts: Vec<CheckedFact>) -> Result<Proven, Refusal> {
        self.received.clone().verify(&self.keys, time::parse(10)?, facts.into_iter().map(base::fact::Fact::from).fold(base::fact::Facts::None, base::fact::Facts::with))
    }

    fn written(&self, proven: Proven) -> Result<Trigger, String> {
        written(proven, self.tx)
    }
}

/// The trigger an act makes of `proven` (Decided 2026-11-13b, docs/founder-rulings.md#the-test): `Trigger::written`, which
/// `Act::begin` calls with the id of its first round's transaction, `tx`, which the trigger's leaf holds. The proven claim
/// moves into it: a proven claim has one owner. One `tx` serves every trigger of a check, so two triggers differ only by what
/// the check changes.
fn written(proven: Proven, tx: Uuid) -> Result<Trigger, String> {
    Trigger::written(proven, tx, record::start::Under::of("Trigger", 1).map_err(|r| format!("{r:?}"))?).map_err(|r| format!("a trigger refused: {r:?}"))
}


fn declared(fact_type: i64, low: i64, high: i64) -> Result<FactDeclaration, String> {
    let limits = good("limits", StatedLimits::spanned(good("a fact type", base::fact::FactType::from_number(fact_type))?, low, high))?;
    good("a declaration", FactDeclaration::parse(&id::issue().to_string(), &limits))
}

fn checked(declaration: &FactDeclaration, value: FactValue) -> Result<CheckedFact, String> {
    good("a fact", declaration.check(&value))
}

/// A stored row's cells in the order of its columns, as the store gives them back, by the store's one statement of it
/// (`Cell::read_back`).
fn cells<S: Stored>(stored: &S) -> Result<Vec<Cell>, String> {
    Ok(good("cells", stored.cells())?.into_iter().map(Cell::read_back).collect())
}

/// The row with the cell of `column` replaced: its place in the one order of the row's columns, found by its case.
fn replaced<S: Stored>(mut row: Vec<Cell>, column: S::Column, value: Cell) -> Result<Vec<Cell>, String> {
    let at = S::columns().iter().position(|own| *own == column).ok_or_else(|| String::from("no such column"))?;
    *row.get_mut(at).ok_or_else(|| String::from("a cell short"))? = value;
    Ok(row)
}

/// A row read back from its cells in the order of its columns, as the store reads it (`store::stored::Row`).
fn read_back<S: Reads>(row: &[Cell]) -> Result<S, S::Refusal> {
    S::read(&store::stored::Row::of(S::columns(), row))
}

#[test]
fn correct_a_trigger_holds_its_checked_facts_in_its_leaf_and_may_state_none() -> Result<(), String> {
    let signed = Signed::new()?;
    let (number, flag) = (declared(6, 0, 100)?, declared(3, 0, 1)?);
    let none = signed.written(good("no fact", signed.proven(Vec::new()))?)?;
    let two = signed.written(good("two facts", signed.proven(vec![checked(&number, FactValue::number(5))?, checked(&flag, FactValue::yes_no(true))?]))?)?;
    let swapped = signed.written(good("the two in another order", signed.proven(vec![checked(&flag, FactValue::yes_no(true))?, checked(&number, FactValue::number(5))?]))?)?;
    let other = signed.written(good("another value", signed.proven(vec![checked(&number, FactValue::number(6))?, checked(&flag, FactValue::yes_no(true))?]))?)?;
    if !none.facts().is_empty() || two.facts().len() != 2 {
        return Err(String::from("a trigger holds other facts than it was proven with"));
    }
    if two.leaf() == none.leaf() || two.leaf() == other.leaf() {
        return Err(String::from("a trigger's leaf does not hold its facts"));
    }
    if swapped != two {
        return Err(String::from("the same facts stated in another order make another trigger"));
    }
    let rows = two.fact_rows();
    if rows.len() != 2 || rows.iter().any(|row| row.trigger() != two.id() || row.wall() != two.wall()) {
        return Err(String::from("a trigger's fact rows are not its own"));
    }
    Ok(())
}

#[test]
fn enforced_a_trigger_stating_one_attribute_twice_is_refused() -> Result<(), String> {
    let signed = Signed::new()?;
    let number = declared(6, 0, 100)?;
    want(
        "one attribute twice",
        signed.proven(vec![checked(&number, FactValue::number(5))?, checked(&number, FactValue::number(6))?]),
        Refusal::FactAttributeRepeated,
    )?;
    want("the same fact twice", signed.proven(vec![checked(&number, FactValue::number(5))?; 2]), Refusal::FactAttributeRepeated)
}

#[test]
fn audited_a_stored_trigger_is_itself_only_with_its_own_facts() -> Result<(), String> {
    let signed = Signed::new()?;
    let (number, flag) = (declared(6, 0, 100)?, declared(3, 0, 1)?);
    let trigger = signed.written(good("two facts", signed.proven(vec![checked(&number, FactValue::number(5))?, checked(&flag, FactValue::yes_no(true))?]))?)?;
    let row = cells(&trigger.row())?;
    let mut facts: Vec<Fact> = Vec::new();
    for fact in trigger.fact_rows().iter().rev() {
        facts.push(good("a fact read back", read_back::<FactRow<'_, base::mark::Read>>(&cells(fact)?))?.into_fact());
    }
    let stored = || good("the trigger row read back", read_back::<trigger::Row<'_, base::mark::Read>>(&row));
    if good("the row with its facts", stored()?.checked(facts.clone()))? != trigger {
        return Err(String::from("a stored trigger with its facts, in any order, read back as another"));
    }
    want("the row with no facts", stored()?.checked(Vec::new()), Refusal::LeafMismatch)?;
    let one: Vec<Fact> = facts.iter().take(1).cloned().collect();
    want("the row missing a fact", stored()?.checked(one), Refusal::LeafMismatch)?;
    let changed = replaced::<FactRow>(cells(&trigger.fact_rows().into_iter().next().ok_or("no fact row")?)?, FactColumn::Value, Cell::Bytes(6_i64.to_be_bytes().to_vec()))?;
    let mut tampered = vec![good("a changed fact", read_back::<FactRow<'_, base::mark::Read>>(&changed))?.into_fact()];
    tampered.extend(facts.iter().filter(|fact| fact.attribute() == flag.attribute()).cloned());
    want("the row with a changed fact", stored()?.checked(tampered), Refusal::LeafMismatch)?;
    let mut twice = facts.clone();
    twice.extend(facts);
    want("the row with a fact twice", stored()?.checked(twice), Refusal::FactAttributeRepeated)
}

#[test]
fn correct_a_stored_fact_is_read_back_only_through_its_type() -> Result<(), String> {
    let signed = Signed::new()?;
    let (number, flag) = (declared(6, 0, 100)?, declared(3, 0, 1)?);
    let trigger = signed.written(good("two facts", signed.proven(vec![checked(&number, FactValue::number(5))?, checked(&flag, FactValue::yes_no(true))?]))?)?;
    let row_of = |attribute| -> Result<Vec<Cell>, String> {
        let row = trigger.fact_rows().into_iter().find(|row| row.clone().into_fact().attribute() == attribute).ok_or("no such fact row")?;
        cells(&row)
    };
    want("a number of two bytes", read_back::<FactRow<'_, base::mark::Read>>(&replaced::<FactRow>(row_of(number.attribute())?, FactColumn::Value, Cell::Bytes(vec![1, 2]))?), Refusal::Unit(base::refusal::Refusal::ValueBytesWrongLength))?;
    want("a yes/no of 2", read_back::<FactRow<'_, base::mark::Read>>(&replaced::<FactRow>(row_of(flag.attribute())?, FactColumn::Value, Cell::Bytes(vec![2]))?), Refusal::Unit(base::refusal::Refusal::ValueFlagInvalid))?;
    want("a yes/no of no byte", read_back::<FactRow<'_, base::mark::Read>>(&replaced::<FactRow>(row_of(flag.attribute())?, FactColumn::Value, Cell::Bytes(Vec::new()))?), Refusal::Unit(base::refusal::Refusal::ValueBytesWrongLength))?;
    want("a type no fact has", read_back::<FactRow<'_, base::mark::Read>>(&replaced::<FactRow>(row_of(flag.attribute())?, FactColumn::FactType, Cell::Int(9))?), Refusal::Unit(base::refusal::Refusal::FactTypeUnknown))
}

#[test]
fn connected_the_trigger_facts_table_is_keyed_by_attribute_and_references_its_trigger() -> Result<(), String> {
    let sql = <FactRow>::table().to_string(PostgresQueryBuilder);
    for part in [
        "CREATE TABLE \"trigger_facts\"",
        "CONSTRAINT \"trigger_facts_key\" PRIMARY KEY (\"wall\", \"trigger_id\", \"attribute_id\")",
        "CONSTRAINT \"trigger_facts_trigger\" FOREIGN KEY (\"wall\", \"trigger_id\") REFERENCES \"triggers\" (\"wall\", \"id\")",
        "CONSTRAINT \"trigger_facts_type_known\" CHECK",
    ] {
        if !sql.contains(part) {
            return Err(format!("want {part} in {sql}"));
        }
    }
    Ok(())
}
