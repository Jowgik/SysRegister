//! The unit kinds (founder, 2026-11-16: "kinds are generic description. unit is a realized atom with kinds properties. a unit
//! can have it's own extension/ mod of kinds."; 2026-11-17: "Q9 is correct. facts are kinds. common measures are per wall"): a
//! kind version is versioned data, its name, its version and the attributes of its facts, each the attribute of one of the wall's
//! fact declarations, which holds its type and limits; a wall holds one version in force per kind (`unit::shelf::Shelf`, the one
//! registry of kind versions); a unit is an atom realized with its kind (`unit::shelf::Version::realize`, the one door). Pure: no
//! database. No assert macro (clippy.toml): each check returns `Result<(), String>`.

use base::fact::FactValue;
use unit::records::Describes;
use base::id::{self, Uuid};
use base::refusal::Refusal as UnitRefusal;
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::declaration::refusal::{FactRefusal, Refusal as DeclarationRefusal};
use record::start::Start;
use record::value::{Permit, Sides};
use unit::access::Access;
use unit::records::{Entity, Sensitivity, Stateful};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::{Shelf, Version};
pub(crate) use fixture::outcome::{shown};

/// The attribute every kind of these checks states its state by.
const STATE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c01);

/// A fact kind of a whole number from `least` to `most`, of an attribute of its own.
fn number(least: i64, most: i64) -> Result<FactDeclaration, String> {
    FactDeclaration::parse(&id::issue().to_string(), &StatedLimits::number(least, most)).map_err(shown)
}

/// A kind stated with the attribute of each of `facts`.
fn stated(facts: Vec<FactDeclaration>) -> Result<Entity, String> {
    let mut kind = Entity::new(STATE, "open", Sensitivity::NotSensitive, Access::Open).map_err(shown)?;
    for fact in facts {
        kind = kind.with(fact.attribute(), Sensitivity::NotSensitive).map_err(shown)?;
    }
    Ok(kind)
}

/// `kinds` with the kind named `name`, stated with `facts`, in force.
fn declared(kinds: &Shelf<Entity>, name: &str, facts: Vec<FactDeclaration>) -> Result<Shelf<Entity>, String> {
    kinds.declared(name, stated(facts)?).map(|(next, _version)| next).map_err(shown)
}

/// The version of the kind named `name` in force in `kinds`.
fn in_force<'k>(kinds: &'k Shelf<Entity>, name: &str) -> Result<&'k Version<Entity>, String> {
    kinds.in_force(name).ok_or_else(|| format!("no version of {name} is in force"))
}

/// A record unit's start, read back: the atom a test realizes.
fn start() -> Result<Start<base::mark::Read>, String> {
    Ok(Start::stored(id::issue(), id::issue(), id::issue(), Sides::declare(Permit::Refused, Permit::Allowed), record::start::Under::of("item", 1).map_err(|failure| format!("{failure:?}"))?))
}

#[test]
fn correct_a_kinds_first_version_is_one_and_each_next_is_the_last_plus_one() -> Result<(), String> {
    let none = Shelf::of(id::issue());
    let one = declared(&none, "item", vec![number(1, 100)?])?;
    let two = declared(&one, "item", vec![number(1, 100)?])?;
    let three = declared(&two, "item", Vec::new())?;
    let versions = [in_force(&one, "item")?.version(), in_force(&two, "item")?.version(), in_force(&three, "item")?.version()];
    if versions == [1, 2, 3] { Ok(()) } else { Err(format!("three versions of one kind were numbered {versions:?}, not [1, 2, 3]")) }
}

#[test]
fn correct_one_version_in_force_per_kind_per_wall() -> Result<(), String> {
    let wall = id::issue();
    let none = Shelf::of(wall);
    let kinds = declared(&declared(&declared(&none, "item", Vec::new())?, "customer", Vec::new())?, "item", Vec::new())?;
    let (item, customer) = (in_force(&kinds, "item")?, in_force(&kinds, "customer")?);
    if item.version() != 2 || customer.version() != 1 {
        return Err(format!("in force: item {}, customer {}; want item 2 and customer 1", item.version(), customer.version()));
    }
    if none.in_force("item").is_some() || Shelf::<Entity>::of(id::issue()).in_force("item").is_some() {
        return Err(String::from("a kind is in force where no act declared it: before its declaration, or in another wall"));
    }
    if kinds.wall() == wall { Ok(()) } else { Err(format!("the kinds are of {}, not of their wall {wall}", kinds.wall())) }
}

#[test]
fn immutable_a_new_version_leaves_the_version_before_it_and_its_units_as_they_were() -> Result<(), String> {
    let none = Shelf::of(id::issue());
    let one = declared(&none, "item", vec![number(1, 100)?])?;
    let before = in_force(&one, "item")?.clone();
    let realized = start()?;
    let unit = before.realize(realized.clone());
    let two = declared(&one, "item", vec![number(0, 5)?])?;
    if in_force(&one, "item")? != &before {
        return Err(String::from("declaring version 2 changed version 1 where it was held"));
    }
    if in_force(&two, "item")? == &before {
        return Err(String::from("version 2 is version 1"));
    }
    if unit.version() == 1 && unit.kind() == "item" && unit.atom() == &realized {
        Ok(())
    } else {
        Err(format!("a unit realized under version 1 reads {unit:?} after version 2"))
    }
}

#[test]
fn correct_a_fact_kind_holds_its_type_and_limits_and_refuses_a_fact_outside_them() -> Result<(), String> {
    let quantity = number(1, 100)?;
    let attribute = quantity.attribute();
    let kinds = declared(&Shelf::of(id::issue()), "item", vec![quantity.clone()])?;
    let kind = in_force(&kinds, "item")?;
    // The kind holds the attribute; its type and limits are held once, by the wall's fact declaration of that attribute.
    let fact = kind.body().mark(attribute).map(|_mark| &quantity).ok_or_else(|| String::from("the kind does not describe the attribute it was stated with"))?;
    match fact.check(&FactValue::number(101)) {
        Err(FactRefusal::FactAboveRange) => {}
        other => return Err(format!("101 over 100: want FactAboveRange (JG083), got {other:?}")),
    }
    match fact.check(&FactValue::text("ten").map_err(shown)?) {
        Err(FactRefusal::Declaration(DeclarationRefusal::ValueTypeMismatch)) => {}
        other => return Err(format!("a text for a number: want ValueTypeMismatch (JG060), got {other:?}")),
    }
    let checked = fact.check(&FactValue::number(50)).map_err(shown)?;
    if checked.attribute() != attribute || checked.value() != &FactValue::number(50) {
        return Err(format!("50 in 1 to 100 checked as {checked:?}"));
    }
    if kind.body().mark(id::issue()).is_some() {
        return Err(String::from("the kind describes an attribute it was not stated with"));
    }
    let held = kind.body().attributes().filter(|each| *each != STATE).count();
    if held == 1 { Ok(()) } else { Err(format!("one fact kind stated, {held} held")) }
}

#[test]
fn correct_a_kind_holds_one_fact_kind_per_attribute() -> Result<(), String> {
    let quantity = number(1, 100)?;
    let attribute = quantity.attribute();
    match stated(vec![quantity])?.with(attribute, Sensitivity::NotSensitive) {
        Err(KindRefusal::AttributeRepeated) => Ok(()),
        other => Err(format!("one attribute {attribute} stated twice: want AttributeRepeated (JG1204), got {other:?}")),
    }
}

#[test]
fn correct_a_kind_name_a_text_column_does_not_hold_is_refused_beside_one_it_holds() -> Result<(), String> {
    match Shelf::<Entity>::of(id::issue()).declared("it\u{0}em", stated(Vec::new())?) {
        Err(KindRefusal::Unit(UnitRefusal::TextHoldsNul)) => {}
        other => return Err(format!("a name holding NUL: want TextHoldsNul, got {other:?}")),
    }
    Shelf::<Entity>::of(id::issue()).declared("item", stated(Vec::new())?).map(|_named| ()).map_err(shown)
}

#[test]
fn correct_a_unit_is_its_atom_realized_with_its_kinds_name_and_version() -> Result<(), String> {
    let kinds = declared(&declared(&Shelf::of(id::issue()), "item", Vec::new())?, "item", vec![number(1, 100)?])?;
    let realized = start()?;
    let unit = in_force(&kinds, "item")?.realize(realized.clone());
    if unit.atom() == &realized && unit.kind() == "item" && unit.version() == 2 {
        Ok(())
    } else {
        Err(format!("a unit realized with item version 2 reads {unit:?}"))
    }
}

#[test]
fn deterministic_the_same_statements_make_the_same_kinds_in_any_order_of_their_facts() -> Result<(), String> {
    let wall = id::issue();
    let (quantity, price) = (number(1, 100)?, number(0, 1_000)?);
    let first = declared(&declared(&Shelf::of(wall), "item", vec![quantity.clone(), price.clone()])?, "item", vec![quantity.clone()])?;
    let again = declared(&declared(&Shelf::of(wall), "item", vec![price, quantity.clone()])?, "item", vec![quantity])?;
    if first == again { Ok(()) } else { Err(format!("the same statements made {first:?} and {again:?}")) }
}
