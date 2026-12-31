//! The four open points of a unit's mod (docs/sync.md item 6, design.md 4 "Mods"), each built from the rulings and run, one test a bar.
//! Built: (a) a mod stated after a unit's start is judged by `judge::restated` against the unit's kind and every block that contains
//! it, the unit's standing must be one the mod names, and the history is the caller's; (b) a mod that changes nothing is refused with
//! its own code (`ModRefusal::ChangesNothing`, JG1269) at `Mod::changing` and at `judge::mod_of`, as a restatement that changes nothing
//! is refused and writes nothing (founder-rulings.md, 2026-11-14); (c) a wall's move to a new version is refused while any unit,
//! modded or not, would break under it, a modded unit read by the state attribute its own mod holds it to, the blockers named;
//! (d) a node is a unit of its atom and carries a mod like any unit, judged by the same doors. Stopped: where a later mod is recorded,
//! what a version change does to a whole-body mod (docs/runs/2026-11-19/lanes/mods/open.md). No assert macro (clippy.toml): each check
//! returns `Result<(), Failure>` (`support::failure`).

mod compile;
mod moved;

use support::project::sealer;

use base::fact::{Fact, FactValue};
use base::id::Uuid;
use engine::command::ActFacts;
use engine::kind_rules::act_plan::{AssertedBy, Blocks, InMeasure, Under, Pinning, Standing, Stated};
use engine::declaration::Terms;
use engine::declaration::fact::{FactDeclaration, FactDeclarationRow, StatedLimits};
use engine::kind_rules::carried::Carried;
use engine::kind_rules::judge::{ModJudged, Unmodded};
use engine::kind_rules::kinds::{HeldKind, WallKinds};
use engine::kind_rules::refusal::Rule;
use record::start::Modded;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Barrier};
use std::time::Instant;
use unit::access::Access;
use unit::membership::{Count, Direction, Membership};
use unit::mods::{Mod, ModRefusal, shift_by};
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::{Body, Shelf, Version};
use fixture::standing::kinds_of;
use support::failure::Failure;

pub(crate) const KIND: &str = "listing";
const STATE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b01);
const OTHER: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b02);
const PROJECT: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b03);
const NODE_ATTRIBUTE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0b04);

/// The kind "listing": open, then sold or held, its state stated under `state`.
pub(crate) fn listing(state: Uuid) -> Result<Entity, Failure> {
    fixture::listing::listing(state, &[("open", "sold"), ("open", "held")])
}

/// The body of a mod of "listing" that drops the step to held: it allows less.
pub(crate) fn no_hold(state: Uuid) -> Result<Entity, Failure> {
    fixture::listing::listing(state, &[("open", "sold")])
}

/// The version 2 of "listing" that drops the state sold.
pub(crate) fn without_sold(state: Uuid) -> Result<Entity, Failure> {
    fixture::listing::listing(state, &[("open", "held")])
}

/// The versions of "listing" a project declares one after another, from the bodies `bodies`.
pub(crate) fn declared(bodies: Vec<Entity>) -> Result<Vec<Version<Entity>>, Failure> {
    let mut shelf = Shelf::<Entity>::of(PROJECT);
    let mut made = Vec::new();
    for body in bodies {
        let (next, held) = shelf.declared(KIND, body)?;
        shelf = next;
        made.push(held);
    }
    Ok(made)
}

/// The kind property of a unit of "listing" at the version of `base`, modded by `body`.
fn modded_under(base: &Version<Entity>, body: Entity) -> Result<Under, Failure> {
    Ok(Under::modded(KIND, base.version(), modded_of(base, body)?)?)
}

/// The mod body `body` of `base` as a kind property field.
fn modded_of(base: &Version<Entity>, body: Entity) -> Result<Modded, Failure> {
    let made = Mod::of(base, body)?;
    Ok(Modded::of(made.class().number(), &made.encoded())?)
}

/// The kind property of a unit of "listing" at the version of `base`, modded by the identical body: a mod that changes nothing,
/// which `Mod::of` refuses, so it is read from the version's own bytes for `mod_of` to judge.
fn modded_identical(base: &Version<Entity>) -> Result<Modded, Failure> {
    Ok(Modded::of(base.class().number(), &base.encoded())?)
}

/// A standing of units with pins and states, and of blocks: what the wall's memory answers, held by a test.
#[derive(Clone)]
struct Stand {
    pins: Vec<(Uuid, Under)>,
    by_unit: BTreeMap<Uuid, Under>,
    states: BTreeMap<(Uuid, Uuid), String>,
    blocks: BTreeMap<Uuid, Vec<Uuid>>,
}

impl Stand {
    const fn empty() -> Self {
        Self { pins: Vec::new(), by_unit: BTreeMap::new(), states: BTreeMap::new(), blocks: BTreeMap::new() }
    }

    /// The unit `unit`, pinned to `pin`, in the state `state` stated under `attribute`.
    fn with(mut self, unit: u128, pin: Under, attribute: Uuid, state: &str) -> Self {
        let unit = Uuid::from_u128(unit);
        let _earlier = self.by_unit.insert(unit, pin.clone());
        self.pins.push((unit, pin));
        let _old = self.states.insert((unit, attribute), state.to_owned());
        self
    }

    /// The unit `unit` is held by the blocks `held`.
    fn in_blocks(mut self, unit: u128, held: &[u128]) -> Self {
        let _old = self.blocks.insert(Uuid::from_u128(unit), held.iter().map(|block| Uuid::from_u128(*block)).collect());
        self
    }
}

impl Standing for Stand {
    fn fact(&self, unit: Uuid, attribute: Uuid) -> Stated {
        match self.states.get(&(unit, attribute)).map(FactValue::text) {
            Some(Ok(value)) => Stated::Holds(value),
            Some(Err(_)) | None => Stated::NeverStated,
        }
    }

    fn facts_of(&self, _unit: Uuid) -> Vec<Fact> {
        Vec::new()
    }

    fn pin_of(&self, unit: Uuid) -> Pinning {
        match self.by_unit.get(&unit) {
            Some(pin) => Pinning::Under(pin.clone()),
            None => Pinning::UnknownUnit,
        }
    }

    fn nodes_pinned(&self, _kind: &str) -> BTreeMap<Uuid, BTreeSet<Uuid>> {
        BTreeMap::new()
    }

    fn units_pinned(&self, kind: &str) -> Vec<Uuid> {
        self.pins.iter().filter(|(_unit, pin)| pin.name() == kind).map(|(unit, _pin)| *unit).collect()
    }

    fn nodes_holding(&self, _unit: Uuid) -> BTreeSet<Uuid> {
        BTreeSet::new()
    }

    fn agent_of(&self, _unit: Uuid, _attribute: Uuid) -> AssertedBy {
        AssertedBy::NeverStated
    }

    fn holding_of(&self, _unit: Uuid, _measure: Uuid) -> InMeasure {
        InMeasure::NeverOpened
    }

    fn blocks_containing(&self, unit: Uuid) -> Blocks {
        Blocks::Containing(self.blocks.get(&unit).into_iter().flatten().copied().collect())
    }
}

const fn id(unit: u128) -> Uuid {
    Uuid::from_u128(unit)
}

/// The wall kinds that hold version 1 of "listing", and version 1 itself.
fn one() -> Result<(WallKinds, Version<Entity>), Failure> {
    let versions = declared(vec![listing(STATE)?])?;
    let first = versions.first().cloned().ok_or_else(|| Failure::missing("version 1", &versions))?;
    Ok((kinds_of(&versions)?, first))
}

/// Version 1 and version 2 of "listing" as a project declares them.
fn both() -> Result<(Version<Entity>, Version<Entity>), Failure> {
    let versions = declared(vec![listing(STATE)?, without_sold(STATE)?])?;
    Ok((versions.first().cloned().ok_or_else(|| Failure::missing("version 1", &versions))?, versions.get(1).cloned().ok_or_else(|| Failure::missing("version 2", &versions))?))
}

/// The wall kinds that hold versions 1 and 2 of "listing", the second in force.
fn two() -> Result<(WallKinds, Version<Entity>), Failure> {
    let (first, second) = both()?;
    Ok((kinds_of(&[first.clone(), second])?, first))
}

/// The wall kinds that hold version 1 only, with version 1 and the version 2 a wall moves to.
fn held_one() -> Result<(WallKinds, Version<Entity>, Version<Entity>), Failure> {
    let (first, second) = both()?;
    Ok((kinds_of(std::slice::from_ref(&first))?, first, second))
}

fn unmodded<T: std::fmt::Debug>(got: &Result<T, Unmodded>) -> String {
    match got {
        Ok(held) => format!("{held:?}"),
        Err(cause) => format!("refused {cause:?} {}", cause.code()),
    }
}

fn unit_version(held: &engine::kind_rules::kinds::Held) -> i64 {
    held.version()
}

// ---- (a) a mod stated after a unit's start ----

#[test]
fn correct_a_a_mod_stated_after_the_start_is_judged_against_the_kind_and_refused_when_the_unit_stands_in_a_state_it_does_not_name() -> Result<(), Failure> {
    let (kinds, base) = one()?;
    let stand = Stand::empty().with(1, Under::of(KIND, 1)?, STATE, "open").with(2, Under::of(KIND, 1)?, STATE, "held");
    let tight = modded_of(&base, no_hold(STATE)?)?;
    let in_open = kinds.restated(id(1), &tight, &stand);
    let in_held = kinds.restated(id(2), &tight, &stand);
    support::say!("[correct_a] a mod that drops the step to held, stated for a unit in open: {}; for a unit in held: {}", unmodded(&in_open), unmodded(&in_held));
    let good = in_open.map(|judged| judged.shift().clone()) == Ok(shift_by([unit::mods::Change::Tightens]));
    let code = in_held.as_ref().err().map(Unmodded::code);
    if good && in_held == Err(Unmodded::Mod(ModRefusal::BreaksUnit)) && code == Some("JG1270") { Ok(()) } else { Err(Failure::unrefused(&ModRefusal::BreaksUnit, &(good, &in_held)).within("whether the mod tightens for the unit in open, and the mod stated for the unit in held")) }
}

#[test]
fn correct_a_b_a_later_mod_of_a_unit_of_no_kind_or_of_another_class_or_version_is_refused_with_the_cause_of_each() -> Result<(), Failure> {
    let (kinds, base) = two()?;
    let stand = Stand::empty().with(1, Under::of(KIND, 1)?, STATE, "open").with(2, Under::of(KIND, 2)?, STATE, "open");
    let tight = modded_of(&base, no_hold(STATE)?)?;
    let no_kind = kinds.restated(id(9), &tight, &stand);
    let old_version = kinds.restated(id(1), &tight, &stand);
    let wrong_class = Modded::of(<Membership as Body>::CLASS.number(), tight.body())?;
    let misclassed = kinds.restated(id(2), &wrong_class, &stand);
    support::say!("[correct_a] unit of no kind: {}; unit at version 1 while 2 is in force: {}; a mod of another class: {}", unmodded(&no_kind), unmodded(&old_version), unmodded(&misclassed));
    let version_wrong = Err(Unmodded::Rule(Rule::Unit(KindRefusal::ModKindWrong)));
    let class_wrong = Err(Unmodded::Rule(Rule::Unit(KindRefusal::ClassMismatch)));
    if no_kind == Err(Unmodded::Rule(Rule::UnitWithoutKind)) && old_version == version_wrong && misclassed == class_wrong { Ok(()) } else { Err(Failure::unequal("a later mod of a unit of no kind, of another version and of another class", &(Unmodded::Rule(Rule::UnitWithoutKind), &version_wrong, &class_wrong), &(&no_kind, &old_version, &misclassed))) }
}

#[test]
fn connected_a_a_later_mod_is_judged_against_every_block_that_contains_the_unit_and_names_each() -> Result<(), Failure> {
    let (kinds, base) = one()?;
    let stand = Stand::empty().with(1, Under::of(KIND, 1)?, STATE, "open").with(2, Under::of(KIND, 1)?, STATE, "open").in_blocks(1, &[21, 22]);
    let tight = modded_of(&base, no_hold(STATE)?)?;
    let inside = kinds.restated(id(1), &tight, &stand)?;
    let outside = kinds.restated(id(2), &tight, &stand)?;
    support::say!("[connected_a] blocks named for the unit in two blocks: {:?}; for the unit in none: {:?}", inside.blocks(), outside.blocks());
    if *inside.blocks() == Blocks::Containing(vec![id(21), id(22)]) && *outside.blocks() == Blocks::Containing(Vec::new()) { Ok(()) } else { Err(Failure::unequal("the blocks named for the unit in two blocks and for the unit in none", &([id(21), id(22)], "none"), &(&inside, &outside))) }
}

#[test]
fn immutable_a_judging_a_later_mod_changes_nothing_the_standing_holds_and_the_unit_keeps_its_earlier_mod_for_its_history() -> Result<(), Failure> {
    let (kinds, base) = one()?;
    let first = modded_under(&base, no_hold(STATE)?)?;
    let stand = Stand::empty().with(1, first.clone(), STATE, "open");
    let before = (stand.pin_of(id(1)), stand.fact(id(1), STATE));
    let wider = fixture::listing::listing(STATE, &[("open", "held")])?;
    let judged = kinds.restated(id(1), &modded_of(&base, wider)?, &stand);
    let after = (stand.pin_of(id(1)), stand.fact(id(1), STATE));
    support::say!("[immutable_a] the later mod judged: {}; the unit's pin and state before and after are equal: {}", unmodded(&judged), before == after);
    let pinned = Pinning::Under(first);
    if judged.is_ok() && before == after && before.0 == pinned { Ok(()) } else { Err(Failure::unequal("the later mod judged, and the unit's earlier pin and state after it", &("judged", &pinned, &before), &(&judged, &after))) }
}

#[test]
fn deterministic_a_the_same_later_mod_judged_a_hundred_times_in_any_order_of_the_units_gives_one_judgment() -> Result<(), Failure> {
    let (kinds, base) = one()?;
    let tight = modded_of(&base, no_hold(STATE)?)?;
    let forward = Stand::empty().with(1, Under::of(KIND, 1)?, STATE, "open").with(2, Under::of(KIND, 1)?, STATE, "held").in_blocks(1, &[5, 4]);
    let reversed = Stand::empty().with(2, Under::of(KIND, 1)?, STATE, "held").with(1, Under::of(KIND, 1)?, STATE, "open").in_blocks(1, &[5, 4]);
    let want = kinds.restated(id(1), &tight, &forward);
    let want_held = kinds.restated(id(2), &tight, &forward);
    let mut differing = 0_usize;
    for _round in 0_i32..100_i32 {
        if kinds.restated(id(1), &tight, &reversed) != want || kinds.restated(id(2), &tight, &reversed) != want_held || kinds.restated(id(1), &tight, &forward) != want {
            differing = differing.checked_add(1).ok_or_else(|| Failure::overflow("the count of differing rounds"))?;
        }
    }
    support::say!("[deterministic_a] 100 rounds, {differing} differ; the judgment is {}", unmodded(&want));
    if differing == 0 && want.is_ok() { Ok(()) } else { Err(Failure::unequal("the rounds that differ from the first judgment, and that judgment", &(0_usize, "judged"), &(differing, &want))) }
}

// ---- (b) a mod that changes nothing ----

#[test]
fn correct_b_a_mod_that_changes_nothing_is_refused_with_its_own_code_at_both_doors_and_one_that_changes_something_is_made() -> Result<(), Failure> {
    let (kinds, base) = one()?;
    let same = Mod::of(&base, listing(STATE)?).map(|made| made.encoded());
    let tight = Mod::of(&base, no_hold(STATE)?).map(|made| made.encoded());
    let unchanged = Under::modded(KIND, 1, modded_identical(&base)?)?;
    let stand = Stand::empty();
    let judged = kinds.mod_of(id(1), &unchanged, &stand);
    let changed = kinds.mod_of(id(1), &modded_under(&base, no_hold(STATE)?)?, &stand);
    let plain = kinds.mod_of(id(1), &Under::of(KIND, 1)?, &stand);
    support::say!("[correct_b] Mod::changing of the kind's own body: {same:?}; of a tighter body: {}; mod_of the unchanged mod: {}; a tighter one: {}; no mod: {}", tight.is_ok(), unmodded(&judged), unmodded(&changed), unmodded(&plain));
    if same == Err(ModRefusal::ChangesNothing) && tight.is_ok() && judged == Err(Unmodded::Mod(ModRefusal::ChangesNothing)) && changed.is_ok() && plain == Ok(ModJudged::NoMod) { Ok(()) } else { Err(Failure::unequal("the unchanged and the tighter mod at Mod::of, and the unchanged, the tighter and no mod at mod_of", &(ModRefusal::ChangesNothing, "made", ModRefusal::ChangesNothing, "judged", ModJudged::NoMod), &(&same, &tight, &judged, &changed, &plain))) }
}

#[test]
fn ssot_b_the_codes_of_the_mod_causes_are_their_own_and_one_door_judges_a_unit_and_a_node_alike() -> Result<(), Failure> {
    let codes = [
        ModRefusal::ChangesNothing.code(),
        ModRefusal::BreaksUnit.code(),
        Rule::MoveBreaksUnit.code(),
        Rule::Unit(KindRefusal::ModKindWrong).code(),
        Rule::Unit(KindRefusal::Unsatisfiable).code(),
        Rule::Unit(KindRefusal::ClassMismatch).code(),
        Rule::BodyMalformed.code(),
        Rule::UnitOfNoKindInForce.code(),
        Rule::StateStepNotAllowed.code(),
    ];
    let distinct: BTreeSet<&str> = codes.iter().copied().collect();
    let (kinds, base) = one()?;
    let under = Under::modded(KIND, 1, modded_identical(&base)?)?;
    let stand = Stand::empty();
    let as_unit = kinds.mod_of(id(1), &under, &stand);
    let as_node = kinds.mod_of(id(2), &under, &stand);
    support::say!("[ssot_b] codes {codes:?}; the same unchanged mod stated for a unit and for a node is refused alike: {}", as_unit == as_node);
    if distinct.len() == codes.len() && as_unit == Err(Unmodded::Mod(ModRefusal::ChangesNothing)) && as_node == Err(Unmodded::Mod(ModRefusal::ChangesNothing)) { Ok(()) } else { Err(Failure::unequal("the codes, each its own, and the unchanged mod refused for a unit and for a node", &(&codes, ModRefusal::ChangesNothing, ModRefusal::ChangesNothing), &(&distinct, &as_unit, &as_node))) }
}

#[test]
fn deterministic_b_the_refusal_of_a_mod_that_changes_nothing_does_not_depend_on_the_blocks_or_the_standing() -> Result<(), Failure> {
    let (kinds, base) = one()?;
    let under = Under::modded(KIND, 1, modded_identical(&base)?)?;
    let stands = [Stand::empty(), Stand::empty().in_blocks(1, &[1, 2, 3]), Stand::empty().with(1, Under::of(KIND, 1)?, STATE, "sold")];
    let answers: Vec<Result<ModJudged, Unmodded>> = stands.iter().map(|stand| kinds.mod_of(id(1), &under, stand)).collect();
    let first = answers.first().cloned();
    let alike = answers.iter().all(|answer| Some(answer) == first.as_ref());
    support::say!("[deterministic_b] three standings, {} answers, all alike: {alike}", answers.len());
    if alike && first == Some(Err(Unmodded::Mod(ModRefusal::ChangesNothing))) { Ok(()) } else { Err(Failure::unrefused(&ModRefusal::ChangesNothing, &answers).within("each answer over three standings")) }
}

#[test]
fn enforced_b_no_mod_that_changes_nothing_comes_through_a_later_statement_either() -> Result<(), Failure> {
    let (kinds, base) = one()?;
    let stand = Stand::empty().with(1, Under::of(KIND, 1)?, STATE, "open");
    let same = modded_identical(&base)?;
    let refused = kinds.restated(id(1), &same, &stand);
    support::say!("[enforced_b] a mod that changes nothing, stated after the start: {}", unmodded(&refused));
    if refused == Err(Unmodded::Mod(ModRefusal::ChangesNothing)) { Ok(()) } else { Err(Failure::unrefused(&ModRefusal::ChangesNothing, &refused)) }
}

#[test]
fn enforced_b_b_the_old_door_judges_a_mod_that_changes_nothing_so_the_writers_start_is_not_yet_refused_for_it() -> Result<(), Failure> {
    // The writer's door today (writer.rs:1284) is `carried_mod`, which returns a `Rule`; the cause of a mod that changes nothing is
    // not a `Rule` (it is `ModRefusal`, JG1269), so the writer lane switches the call to `mod_of` (needs.md). This check keeps both
    // doors in view: `carried_mod` still judges what it judged, and `mod_of` refuses only what changes nothing.
    let (kinds, base) = one()?;
    let same = Under::modded(KIND, 1, modded_identical(&base)?)?;
    let stand = Stand::empty();
    let old = kinds.carried_mod(id(1), &same, &stand).map(|judged| match judged { ModJudged::Judged(held) => Some(held.shift().clone()), ModJudged::NoMod => None });
    let new = kinds.mod_of(id(1), &same, &stand);
    support::say!("[enforced_b] carried_mod of a mod that changes nothing: {old:?}; mod_of: {}", unmodded(&new));
    if old == Ok(Some(shift_by([]))) && new == Err(Unmodded::Mod(ModRefusal::ChangesNothing)) { Ok(()) } else { Err(Failure::unequal("a mod that changes nothing at carried_mod and at mod_of", &(Some(shift_by([])), ModRefusal::ChangesNothing), &(&old, &new))) }
}

// ---- (c) a wall's move to a new version judged against modded units ----

/// The move to `second`, a version of "listing", by a wall that holds version 1: the project is a real wall on Postgres that declared
/// `second` by its own act (design.md 4.7: "A developer's kinds are held once, in the project, a wall of definitions with no business
/// data"), and the move carries that act as the project's wall sealed it, under the project's own id.
fn move_to(second: &Version<Entity>) -> Result<Carried, Failure> {
    let declaration = FactDeclaration::parse(&STATE.to_string(), &StatedLimits::text(1, 1_048_576, engine::declaration::format::every()))?;
    let (first, _second) = both()?;
    let (project, declaring) = support::project::project_declaring(&[&first, second], &[STATE])?;
    Ok(Carried::moved(project, second, declaring, [&declaration])?)
}

/// The move to `second` through the declaration door (JG056): the wall declares the state attribute the version names, so the door
/// gives the `Carried` that `carry` alone takes.
fn declared_move(kinds: &WallKinds, second: &Version<Entity>) -> Result<Carried, Failure> {
    let wall = kinds.wall();
    let row = FactDeclarationRow::stored(wall, wall, 1, STATE, &StatedLimits::text(1, 1_048_576, engine::declaration::format::every()))?;
    let standing = Terms::of(wall, vec![row], &BTreeMap::new(), Vec::new(), &BTreeMap::new())?;
    let facts = move_to(second)?.facts()?;
    match Carried::read(&facts.into_iter().collect::<ActFacts>(), &[], |_asked| Ok(standing.clone()))? {
        Some(carried) => Ok(carried),
        None => Err(Failure::missing("kind version the move states", second)),
    }
}

#[test]
fn correct_c_a_move_that_drops_a_state_is_refused_while_a_modded_unit_or_a_plain_one_stands_in_it_and_the_blockers_are_named_in_the_order_of_their_ids() -> Result<(), Failure> {
    let (kinds, base, second) = held_one()?;
    let tight = modded_under(&base, no_hold(STATE)?)?;
    let stand = Stand::empty().with(9, tight.clone(), STATE, "sold").with(3, Under::of(KIND, 1)?, STATE, "sold").with(5, tight, STATE, "open").with(4, Under::of(KIND, 1)?, STATE, "held");
    let tx = base::id::issue();
    let named = kinds.blocking(&move_to(&second)?, tx, 0, &stand)?;
    let carried = kinds.carry(&declared_move(&kinds, &second)?, tx, 0, &stand, &sealer().key()).map(|_after| ());
    support::say!("[correct_c] blockers of the move that drops sold: {named:?}; the move: {carried:?}");
    if named == [id(3), id(9)] && carried == Err(Rule::MoveBreaksUnit) { Ok(()) } else { Err(Failure::unequal("the blockers of the move that drops sold, and the move", &([id(3), id(9)], Rule::MoveBreaksUnit), &(&named, &carried))) }
}

#[test]
fn correct_c_b_a_move_no_unit_breaks_is_applied_beside_modded_units_and_a_modded_unit_is_read_by_the_attribute_its_own_mod_states_by() -> Result<(), Failure> {
    let (kinds, base, second) = held_one()?;
    let tight = modded_under(&base, no_hold(STATE)?)?;
    let ok = Stand::empty().with(1, tight, STATE, "open").with(2, Under::of(KIND, 1)?, STATE, "held");
    let tx = base::id::issue();
    let applied = kinds.carry(&declared_move(&kinds, &second)?, tx, 0, &ok, &sealer().key()).map(|after| after.in_force(KIND).map(unit_version));
    // A mod that turns the state attribute: its unit states its state under OTHER, in sold, which version 2 does not name.
    let turned = modded_under(&base, no_hold(OTHER)?)?;
    let hidden = Stand::empty().with(7, turned, OTHER, "sold");
    let named = kinds.blocking(&move_to(&second)?, base::id::issue(), 0, &hidden)?;
    support::say!("[correct_c] the move beside a modded unit in open and a plain one in held: {applied:?}; a modded unit whose mod turned the state attribute, in sold: blockers {named:?}");
    if applied == Ok(Some(2)) && named == [id(7)] { Ok(()) } else { Err(Failure::unequal("the version in force after a move no unit breaks, and the blocker whose mod turned its state attribute", &(Some(2_i64), [id(7)]), &(&applied, &named))) }
}

#[test]
fn connected_c_a_move_names_the_units_of_the_kind_it_moves_and_no_unit_of_another_kind() -> Result<(), Failure> {
    let (kinds, base, second) = held_one()?;
    let tight = modded_under(&base, no_hold(STATE)?)?;
    let stand = Stand::empty().with(1, Under::of("another", 1)?, STATE, "sold").with(2, tight, STATE, "sold");
    let named = kinds.blocking(&move_to(&second)?, base::id::issue(), 0, &stand)?;
    support::say!("[connected_c] a unit of another kind in sold and a modded unit of listing in sold: blockers {named:?}");
    if named == [id(2)] { Ok(()) } else { Err(Failure::unequal("the blockers, units of the kind moved alone", &[id(2)], &named)) }
}

#[test]
fn immutable_c_judging_a_move_changes_no_pin_no_mod_and_no_kind_the_wall_held() -> Result<(), Failure> {
    let (kinds, base, second) = held_one()?;
    let tight = modded_under(&base, no_hold(STATE)?)?;
    let stand = Stand::empty().with(1, tight.clone(), STATE, "sold");
    let before = (stand.pin_of(id(1)), kinds.in_force(KIND).map(unit_version));
    let tx = base::id::issue();
    let refused = kinds.carry(&declared_move(&kinds, &second)?, tx, 0, &stand, &sealer().key()).map(|_after| ());
    let after = (stand.pin_of(id(1)), kinds.in_force(KIND).map(unit_version));
    support::say!("[immutable_c] the move refused ({refused:?}); the unit's pin and the version in force are unchanged: {}", before == after);
    let want = (Pinning::Under(tight), Some(1));
    if refused == Err(Rule::MoveBreaksUnit) && before == after && before.0 == want.0 && before.1 == want.1 { Ok(()) } else { Err(Failure::unequal("the move, and the unit's pin and the version in force before and after it", &(Rule::MoveBreaksUnit, &want, &want), &(&refused, &before, &after))) }
}

#[test]
fn deterministic_c_the_blockers_of_a_move_are_the_same_whatever_the_order_the_standing_holds_the_units_in() -> Result<(), Failure> {
    let (kinds, base, second) = held_one()?;
    let tight = modded_under(&base, no_hold(STATE)?)?;
    let units = [(4_u128, tight.clone()), (1, Under::of(KIND, 1)?), (8, tight), (2, Under::of(KIND, 1)?)];
    let forward = units.iter().fold(Stand::empty(), |stand, (unit, pin)| stand.with(*unit, pin.clone(), STATE, "sold"));
    let backward = units.iter().rev().fold(Stand::empty(), |stand, (unit, pin)| stand.with(*unit, pin.clone(), STATE, "sold"));
    let tx = base::id::issue();
    let (one_way, other_way) = (kinds.blocking(&move_to(&second)?, tx, 0, &forward)?, kinds.blocking(&move_to(&second)?, tx, 0, &backward)?);
    support::say!("[deterministic_c] blockers {one_way:?} and {other_way:?}");
    if one_way == other_way && one_way == [id(1), id(2), id(4), id(8)] { Ok(()) } else { Err(Failure::unequal("the blockers with the units held in one order and in the other", &[id(1), id(2), id(4), id(8)], &(&one_way, &other_way))) }
}

// ---- (d) a node carries a mod like any unit ----

fn node_kind(top: usize) -> Result<Membership, Failure> {
    Ok(Membership::stating(NODE_ATTRIBUTE, Sensitivity::NotSensitive, Access::Open, &["open"], &["item"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "item", Count::at_most(top), Count::any()))
        .and_then(unit::membership::Stating::declared)?)
}

/// The wall kinds that hold the membership kind "board" with a node count of `top`, its version 1, and the kind property of a node under a mod of it whose count is `body`.
fn board(top: usize, body: usize) -> Result<(WallKinds, Version<Membership>, Under), Failure> {
    let (_shelf, held) = Shelf::<Membership>::of(PROJECT).declared("board", node_kind(top)?)?;
    let kinds = kinds_of(std::slice::from_ref(&held))?;
    let (_body_shelf, body_version) = Shelf::<Membership>::of(PROJECT).declared("board", node_kind(body)?)?;
    let under = Under::modded("board", 1, Modded::of(body_version.class().number(), &body_version.encoded())?)?;
    Ok((kinds, held, under))
}

#[test]
fn correct_d_a_node_carries_a_mod_of_its_kind_judged_like_a_units_and_refused_when_it_changes_nothing_or_names_another_class() -> Result<(), Failure> {
    let (kinds, _held, tighter) = board(4, 2)?;
    let (_same_kinds, _same_held, same) = board(4, 4)?;
    let stand = Stand::empty();
    let good = kinds.mod_of(id(1), &tighter, &stand);
    let nothing = kinds.mod_of(id(1), &same, &stand);
    let body = match tighter.modding() {
        record::start::Modding::Modded(modded) => modded.body(),
        record::start::Modding::Unmodded => return Err(Failure::missing("mod of the kind property", &tighter)),
    };
    let wrong = Under::modded("board", 1, Modded::of(<Entity as Body>::CLASS.number(), body)?)?;
    let misclassed = kinds.mod_of(id(1), &wrong, &stand);
    support::say!("[correct_d] a node's mod that tightens its kind: {}; one that changes nothing: {}; one of another class: {}", unmodded(&good), unmodded(&nothing), unmodded(&misclassed));
    let shift = match &good {
        Ok(ModJudged::Judged(judged)) => Some(judged.shift().clone()),
        Ok(ModJudged::NoMod) => None,
        Err(_refused) => None,
    };
    if shift == Some(shift_by([unit::mods::Change::Tightens])) && nothing == Err(Unmodded::Mod(ModRefusal::ChangesNothing)) && misclassed == Err(Unmodded::Rule(Rule::Unit(KindRefusal::ClassMismatch))) { Ok(()) } else { Err(Failure::unequal("a node's mod that tightens its kind, one that changes nothing and one of another class", &(shift_by([unit::mods::Change::Tightens]), ModRefusal::ChangesNothing, KindRefusal::ClassMismatch), &(&good, &nothing, &misclassed))) }
}

#[test]
fn connected_d_a_node_pinned_without_a_mod_is_judged_for_a_later_mod_against_the_blocks_that_contain_it() -> Result<(), Failure> {
    let (kinds, held, _tighter) = board(4, 2)?;
    let later = Mod::of(&held, node_kind(3)?)?;
    let modded = Modded::of(later.class().number(), &later.encoded())?;
    let stand = Stand::empty().with(1, Under::of("board", 1)?, NODE_ATTRIBUTE, "open").in_blocks(1, &[30]);
    let judged = kinds.restated(id(1), &modded, &stand);
    support::say!("[connected_d] a mod stated after the beginning of a node held by one block: {}", unmodded(&judged));
    match &judged {
        Ok(found) if *found.blocks() == Blocks::Containing(vec![id(30)]) && *found.shift() == shift_by([unit::mods::Change::Tightens]) => Ok(()),
        Ok(other) => Err(Failure::unequal("the block and the shift of a mod stated after the beginning of a node", &([id(30)], shift_by([unit::mods::Change::Tightens])), other)),
        Err(cause) => Err(Failure::unequal("a mod stated after the beginning of a node held by one block", "judged", cause)),
    }
}

// ---- the doors together ----

#[test]
fn concurrent_twenty_callers_behind_a_barrier_judge_later_mods_and_moves_and_each_gets_the_one_answer() -> Result<(), Failure> {
    let (kinds, base, second) = held_one()?;
    let tight = modded_under(&base, no_hold(STATE)?)?;
    let stand = Arc::new(Stand::empty().with(1, Under::of(KIND, 1)?, STATE, "open").with(2, Under::of(KIND, 1)?, STATE, "held").with(3, tight, STATE, "sold"));
    let mod_body = modded_of(&base, no_hold(STATE)?)?;
    let kinds = Arc::new(kinds);
    let carried = move_to(&second)?;
    let tx = base::id::issue();
    let seen: &Stand = &stand;
    let want = (kinds.restated(id(1), &mod_body, seen), kinds.restated(id(2), &mod_body, seen), kinds.blocking(&carried, tx, 0, seen));
    let gate = Arc::new(Barrier::new(20));
    let joined: Vec<Result<_, Failure>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0_i32..20_i32)
            .map(|_caller| {
                let (kinds, stand, gate, mod_body, carried) = (Arc::clone(&kinds), Arc::clone(&stand), Arc::clone(&gate), mod_body.clone(), carried.clone());
                scope.spawn(move || {
                    let _leader = gate.wait();
                    let seen: &Stand = &stand;
                    (kinds.restated(id(1), &mod_body, seen), kinds.restated(id(2), &mod_body, seen), kinds.blocking(&carried, tx, 0, seen))
                })
            })
            .collect();
        handles.into_iter().map(|handle| handle.join().map_err(|_panicked| Failure::missing("answer of a caller", "a caller that panicked"))).collect()
    });
    let answers = joined.into_iter().collect::<Result<Vec<_>, Failure>>()?;
    let alike = answers.iter().all(|answer| *answer == want);
    support::say!("[concurrent] 20 callers, {} answers, all equal to the single caller's: {alike}", answers.len());
    if alike && answers.len() == 20 { Ok(()) } else { Err(Failure::unequal("the answers of 20 callers, each the single caller's", &want, &answers)) }
}

#[test]
fn load_a_move_over_ten_thousand_units_and_twenty_thousand_mods_judged_cost_no_more_a_unit_than_over_a_thousand() -> Result<(), Failure> {
    let (kinds, base, second) = held_one()?;
    let tight = modded_under(&base, no_hold(STATE)?)?;
    let plain = Under::of(KIND, 1)?;
    let build = |count: u128| (0..count).fold(Stand::empty(), |stand, unit| stand.with(unit, if unit % 2 == 0 { tight.clone() } else { plain.clone() }, STATE, "open"));
    let (small, large) = (build(1_000), build(10_000));
    let carried = move_to(&second)?;
    let time = |stand: &Stand| -> Result<u128, Failure> {
        let clock = Instant::now();
        let named = kinds.blocking(&carried, base::id::issue(), 0, stand)?;
        if named.is_empty() { Ok(clock.elapsed().as_micros()) } else { Err(Failure::standing("blocker where no unit stands in sold", &named)) }
    };
    let (small_us, large_us) = (time(&small)?, time(&large)?);
    let under = Under::modded(KIND, 1, modded_of(&base, no_hold(STATE)?)?)?;
    let expected = kinds.mod_of(id(0), &under, &small);
    let clock = Instant::now();
    for round in 0..20_000_u128 {
        let judged = kinds.mod_of(id(round), &under, &small);
        if judged != expected {
            return Err(Failure::unequal("the mod judged again", &expected, &judged).within(&("round", round)));
        }
    }
    let judging_us = clock.elapsed().as_micros();
    let (per_small, per_large) = (small_us.checked_mul(1000).ok_or_else(|| Failure::overflow("the time a unit"))? / 1_000, large_us.checked_mul(1000).ok_or_else(|| Failure::overflow("the time a unit"))? / 10_000);
    support::say!("[load] move over 1,000 units {small_us} us ({per_small} ns a unit), over 10,000 {large_us} us ({per_large} ns a unit); 20,000 mods judged in {judging_us} us, each the same as the first");
    // A unit costs no more among ten thousand than among a thousand, within 4x of the smaller wall's cost.
    let most = per_small.checked_mul(4).and_then(|four| four.checked_add(1_000)).ok_or_else(|| Failure::overflow("the time a unit"))?;
    if expected.is_ok() && per_large <= most { Ok(()) } else { Err(Failure::unequal("the nanoseconds a unit costs in 10,000, at most, and the first mod", &(most, "judged"), &(per_large, &expected))) }
}
