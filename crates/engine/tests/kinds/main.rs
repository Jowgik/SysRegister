//! The unit kinds (founder, 2026-11-16: "kinds are generic description. unit is a realized atom with kinds properties. a unit
//! can have it's own extension/ mod of kinds."; 2026-11-17: "Q9 is correct. facts are kinds. common measures are per wall"): a
//! kind version is versioned data, its name, its version and the attributes of its facts, each the attribute of one of the wall's
//! fact declarations, which holds its type and limits; a wall holds one version in force per kind (`unit::shelf::Shelf`, the one
//! registry of kind versions); a unit is an atom realized with its kind (`unit::shelf::Version::realize`, the one door). Pure: no
//! database. No assert macro (clippy.toml): each check returns `Result<(), Failure>` (`support::failure`).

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
use support::failure::Failure;

/// The attribute every kind of these checks states its state by.
const STATE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0c01);

/// A fact kind of a whole number from `least` to `most`, of an attribute of its own.
fn number(least: i64, most: i64) -> Result<FactDeclaration, Failure> {
    Ok(FactDeclaration::parse(&id::issue().to_string(), &StatedLimits::number(least, most))?)
}

/// A kind stated with the attribute of each of `facts`.
fn stated(facts: Vec<FactDeclaration>) -> Result<Entity, Failure> {
    let mut kind = Entity::new(STATE, "open", Sensitivity::NotSensitive, Access::Open)?;
    for fact in facts {
        kind = kind.with(fact.attribute(), Sensitivity::NotSensitive)?;
    }
    Ok(kind)
}

/// `kinds` with the kind named `name`, stated with `facts`, in force.
fn declared(kinds: &Shelf<Entity>, name: &str, facts: Vec<FactDeclaration>) -> Result<Shelf<Entity>, Failure> {
    Ok(kinds.declared(name, stated(facts)?).map(|(next, _version)| next)?)
}

/// The version of the kind named `name` in force in `kinds`.
fn in_force<'k>(kinds: &'k Shelf<Entity>, name: &str) -> Result<&'k Version<Entity>, Failure> {
    kinds.in_force(name).ok_or_else(|| Failure::missing("version in force of the kind of this name", name))
}

/// A record unit's start, read back: the atom a test realizes.
fn start() -> Result<Start<base::mark::Read>, Failure> {
    Ok(Start::stored(id::issue(), id::issue(), id::issue(), Sides::declare(Permit::Refused, Permit::Allowed), record::start::Under::of("item", 1)?))
}

#[test]
fn correct_a_kinds_first_version_is_one_and_each_next_is_the_last_plus_one() -> Result<(), Failure> {
    let none = Shelf::of(id::issue());
    let one = declared(&none, "item", vec![number(1, 100)?])?;
    let two = declared(&one, "item", vec![number(1, 100)?])?;
    let three = declared(&two, "item", Vec::new())?;
    let versions = [in_force(&one, "item")?.version(), in_force(&two, "item")?.version(), in_force(&three, "item")?.version()];
    if versions == [1, 2, 3] { Ok(()) } else { Err(Failure::unequal("the numbers of three versions of one kind", &[1, 2, 3], &versions)) }
}

#[test]
fn correct_one_version_in_force_per_kind_per_wall() -> Result<(), Failure> {
    let wall = id::issue();
    let none = Shelf::of(wall);
    let kinds = declared(&declared(&declared(&none, "item", Vec::new())?, "customer", Vec::new())?, "item", Vec::new())?;
    let (item, customer) = (in_force(&kinds, "item")?, in_force(&kinds, "customer")?);
    if item.version() != 2 || customer.version() != 1 {
        return Err(Failure::unequal("the versions of item and customer in force", &(2, 1), &(item.version(), customer.version())));
    }
    let another = Shelf::<Entity>::of(id::issue());
    if none.in_force("item").is_some() || another.in_force("item").is_some() {
        return Err(Failure::unequal("the kind in force before its declaration, and in another wall", "none in either", &(none.in_force("item"), another.in_force("item"))));
    }
    if kinds.wall() == wall { Ok(()) } else { Err(Failure::unequal("the wall of the kinds", &wall, &kinds.wall())) }
}

#[test]
fn immutable_a_new_version_leaves_the_version_before_it_and_its_units_as_they_were() -> Result<(), Failure> {
    let none = Shelf::of(id::issue());
    let one = declared(&none, "item", vec![number(1, 100)?])?;
    let before = in_force(&one, "item")?.clone();
    let realized = start()?;
    let unit = before.realize(realized.clone());
    let two = declared(&one, "item", vec![number(0, 5)?])?;
    let (held, next) = (in_force(&one, "item")?, in_force(&two, "item")?);
    if held != &before {
        return Err(Failure::unequal("version 1 where it was held, once version 2 is declared", &before, held));
    }
    if next == &before {
        return Err(Failure::unequal("version 2", "another version than version 1", next));
    }
    if unit.version() == 1 && unit.kind() == "item" && unit.atom() == &realized {
        Ok(())
    } else {
        Err(Failure::unequal("a unit realized under version 1, read after version 2", &("item", 1, &realized), &unit))
    }
}

#[test]
fn correct_a_fact_kind_holds_its_type_and_limits_and_refuses_a_fact_outside_them() -> Result<(), Failure> {
    let quantity = number(1, 100)?;
    let attribute = quantity.attribute();
    let kinds = declared(&Shelf::of(id::issue()), "item", vec![quantity.clone()])?;
    let kind = in_force(&kinds, "item")?;
    // The kind holds the attribute; its type and limits are held once, by the wall's fact declaration of that attribute.
    let fact = kind.body().mark(attribute).map(|_mark| &quantity).ok_or_else(|| Failure::missing("mark of the attribute the kind was stated with", &(attribute, kind)))?;
    match fact.check(&FactValue::number(101)) {
        Err(FactRefusal::FactAboveRange) => {}
        other => return Err(Failure::unrefused(&FactRefusal::FactAboveRange, &other).within("101 over 100")),
    }
    match fact.check(&FactValue::text("ten")?) {
        Err(FactRefusal::Declaration(DeclarationRefusal::ValueTypeMismatch)) => {}
        other => return Err(Failure::unrefused(&FactRefusal::Declaration(DeclarationRefusal::ValueTypeMismatch), &other).within("a text for a number")),
    }
    let checked = fact.check(&FactValue::number(50))?;
    if checked.attribute() != attribute || checked.value() != &FactValue::number(50) {
        return Err(Failure::unequal("50 in 1 to 100 as it was checked", &(attribute, FactValue::number(50)), &checked));
    }
    let stranger = kind.body().mark(id::issue());
    if stranger.is_some() {
        return Err(Failure::unequal("the mark of an attribute the kind was not stated with", "none", &stranger));
    }
    let held = kind.body().attributes().filter(|each| *each != STATE).count();
    if held == 1 { Ok(()) } else { Err(Failure::unequal("the count of fact kinds held, one stated", &1_usize, &held)) }
}

#[test]
fn correct_a_kind_holds_one_fact_kind_per_attribute() -> Result<(), Failure> {
    let quantity = number(1, 100)?;
    let attribute = quantity.attribute();
    match stated(vec![quantity])?.with(attribute, Sensitivity::NotSensitive) {
        Err(KindRefusal::AttributeRepeated) => Ok(()),
        other => Err(Failure::unrefused(&KindRefusal::AttributeRepeated, &other).within(&("one attribute stated twice", attribute))),
    }
}

#[test]
fn correct_a_kind_name_a_text_column_does_not_hold_is_refused_beside_one_it_holds() -> Result<(), Failure> {
    match Shelf::<Entity>::of(id::issue()).declared("it\u{0}em", stated(Vec::new())?) {
        Err(KindRefusal::Unit(UnitRefusal::TextHoldsNul)) => {}
        other => return Err(Failure::unrefused(&KindRefusal::Unit(UnitRefusal::TextHoldsNul), &other).within("a name holding NUL")),
    }
    Ok(Shelf::<Entity>::of(id::issue()).declared("item", stated(Vec::new())?).map(|_named| ())?)
}

#[test]
fn correct_a_unit_is_its_atom_realized_with_its_kinds_name_and_version() -> Result<(), Failure> {
    let kinds = declared(&declared(&Shelf::of(id::issue()), "item", Vec::new())?, "item", vec![number(1, 100)?])?;
    let realized = start()?;
    let unit = in_force(&kinds, "item")?.realize(realized.clone());
    if unit.atom() == &realized && unit.kind() == "item" && unit.version() == 2 {
        Ok(())
    } else {
        Err(Failure::unequal("a unit realized with item version 2", &("item", 2, &realized), &unit))
    }
}

#[test]
fn deterministic_the_same_statements_make_the_same_kinds_in_any_order_of_their_facts() -> Result<(), Failure> {
    let wall = id::issue();
    let (quantity, price) = (number(1, 100)?, number(0, 1_000)?);
    let first = declared(&declared(&Shelf::of(wall), "item", vec![quantity.clone(), price.clone()])?, "item", vec![quantity.clone()])?;
    let again = declared(&declared(&Shelf::of(wall), "item", vec![price, quantity.clone()])?, "item", vec![quantity])?;
    if first == again { Ok(()) } else { Err(Failure::unequal("the kinds the same statements make in another order", &first, &again)) }
}
