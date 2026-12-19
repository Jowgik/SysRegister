//! Fault 2: the judgment of a unit's mod asks every block that contains the unit (design.md 4: "the act that makes it is judged against
//! every block that contains the unit"). The wall's memory holds no block, so it answers none; a standing that holds blocks is asked of
//! each unit and every one it names is returned.

use crate::shifts::{shown, version};
use base::id::Uuid;
use engine::kind_rules::judge::Judged;
use engine::kind_rules::refusal::Rule;
use std::collections::{BTreeMap};
use unit::membership::{Count, Direction, Membership};
use unit::mods::{Mod, shift_by};
use unit::records::Sensitivity;
use unit::refusal::Refusal;
use unit::shelf::{Shelf, Version};
use fixture::standing::Blocks;

fn node_kind(top: usize) -> Result<Membership, String> {
    Membership::stating(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0e01), Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["item"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "item", Count::at_most(top), Count::any()))
        .and_then(unit::membership::Stating::declared)
        .map_err(shown)
}

#[test]
fn correct_fault2_a_mod_is_judged_against_every_block_that_contains_the_unit_and_against_none_when_none_does() -> Result<(), String> {
    let base: Version<Membership> = version(node_kind(4)?)?;
    let made = Mod::of(&base, node_kind(2)?).map_err(shown)?;
    let (unit, alone) = (Uuid::from_u128(1), Uuid::from_u128(2));
    let (first, second) = (Uuid::from_u128(11), Uuid::from_u128(12));
    let standing = Blocks { held: BTreeMap::from([(unit, vec![first, second])]) };
    let inside = Judged::of(&made, &base, unit, &standing).map_err(|rule| format!("{rule:?}"))?;
    let outside = Judged::of(&made, &base, alone, &standing).map_err(|rule| format!("{rule:?}"))?;
    if *inside.shift() == shift_by([unit::mods::Change::Tightens]) && *inside.blocks() == engine::kind_rules::act_plan::Blocks::Containing(vec![first, second]) && *outside.blocks() == engine::kind_rules::act_plan::Blocks::Containing(Vec::new()) && outside.shift() == inside.shift() { Ok(()) } else { Err(format!("inside {inside:?}, outside {outside:?}")) }
}

#[test]
fn enforced_fault2_a_mod_of_another_kind_than_the_one_it_is_judged_against_is_refused_with_its_own_code() -> Result<(), String> {
    let base: Version<Membership> = version(node_kind(4)?)?;
    let other = Shelf::<Membership>::of(Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0f10)).declared("another", node_kind(4)?).map(|(_shelf, held)| held).map_err(shown)?;
    let made = Mod::of(&base, node_kind(2)?).map_err(shown)?;
    let standing = Blocks { held: BTreeMap::new() };
    let refused = Judged::of(&made, &other, Uuid::from_u128(1), &standing);
    let good = Judged::of(&made, &base, Uuid::from_u128(1), &standing).map(|judged| match judged.blocks() { engine::kind_rules::act_plan::Blocks::Containing(held) => held.len(), engine::kind_rules::act_plan::Blocks::NotBuilt => 0 });
    if refused == Err(Rule::Unit(Refusal::ModKindWrong)) && good == Ok(0) { Ok(()) } else { Err(format!("refused {refused:?}, good {good:?}")) }
}
