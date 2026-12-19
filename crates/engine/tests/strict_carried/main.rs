//! A kind version a wall carries or moves to names only attributes the wall declares (founder-rulings.md#the-test, 2026-11-19: "make
//! engine strict."): `Carried::read` is the one door, and it is read here against the wall's own declarations, built as the
//! writer's memory holds them (`Terms`). Each check is named by its bar. No assert macro (clippy.toml): each returns `Result<(), String>`.
//! The writer's call of the door (`Writer::carried_declared`) is outside this lane's files; its test is the four JG056 checks of
//! tests/bars/kinds, listed in docs/runs/2026-11-19/lanes/strict-carried/needs.md.

use unit::records::Stateful;
use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::command::ActFacts;
use engine::declaration::Terms;
use engine::declaration::fact::{FactDeclarationRow, StatedLimits};
use engine::declaration::refusal::Refusal as Declaration;
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use engine::kind_rules::row::Declaration as Row;
use unit::access::Access;
use unit::agent::Agent;
use unit::membership::{Count, Direction, Membership, Stating};
use unit::operations::Bound;
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Shelf, Version};
use engine::kind_rules::kinds::HeldKind;

/// What a check that could not build its own declarations returns: no check of the door gives it.
const UNBUILT: Cause = Cause::Declaration(Declaration::DeclarationUnknown);
const REFUSED: Cause = Cause::Declaration(Declaration::AttributeNotDeclared);

fn shown<E: std::fmt::Debug>(failure: E) -> String {
    format!("{failure:?}")
}

fn attribute() -> Uuid {
    base::id::issue()
}

/// The wall's standing declarations of `declared`, as `Memory::terms` reads them for the attributes asked.
fn terms(wall: Uuid, declared: &[Uuid], asked: &[Uuid]) -> Result<Terms, String> {
    let any = StatedLimits::text(1, 1_048_576, engine::declaration::format::every());
    let rows = declared
        .iter()
        .zip(1_i64..)
        .filter(|(held, _line)| asked.contains(held))
        .map(|(held, line)| FactDeclarationRow::stored(wall, wall, line, *held, &any))
        .collect::<Result<Vec<_>, _>>()
        .map_err(shown)?;
    Terms::of(wall, rows, &std::collections::BTreeMap::new(), Vec::new(), &std::collections::BTreeMap::new()).map_err(shown)
}

/// The door as the writer calls it: the wall `wall` declares `declared`.
fn door(carried: &Carried, wall: Uuid, declared: &[Uuid]) -> Result<(), Cause> {
    let standing = match terms(wall, declared, declared) {
        Ok(standing) => standing,
        Err(_unbuildable) => return Err(UNBUILT),
    };
    door_with(carried, &standing)
}

/// The door as the writer calls it, with the wall's standing declarations `standing` as given.
fn door_with(carried: &Carried, standing: &Terms) -> Result<(), Cause> {
    let Ok(facts) = carried.facts() else { return Err(UNBUILT) };
    match Carried::read(&facts.into_iter().collect::<ActFacts>(), &[], |_asked| Ok(standing.clone())) {
        Ok(Some(_carried)) => Ok(()),
        Ok(None) => Err(UNBUILT),
        Err(cause) => Err(cause),
    }
}

fn entity(state: Uuid, facts: &[Uuid]) -> Result<Version<Entity>, String> {
    let mut body = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open).map_err(shown)?;
    for fact in facts {
        body = body.with(*fact, Sensitivity::NotSensitive).map_err(shown)?;
    }
    Ok(Shelf::<Entity>::of(Uuid::nil()).declared("purse", body).map_err(shown)?.1)
}

fn agent(state: Uuid, facts: &[Uuid]) -> Result<Version<Agent>, String> {
    let mut body = Agent::new(state, "active", Sensitivity::NotSensitive, Access::Open).map_err(shown)?;
    for fact in facts {
        body = body.with(*fact, Sensitivity::NotSensitive).map_err(shown)?;
    }
    Ok(Shelf::<Agent>::of(Uuid::nil()).declared("agent", body).map_err(shown)?.1)
}

fn membership(state: Uuid, facts: &[Uuid]) -> Result<Version<Membership>, String> {
    let mut stating = Membership::stating(state, Sensitivity::NotSensitive, Access::Open, &["open"], &["member"], Direction::Flat).map_err(shown)?;
    for fact in facts {
        stating = stating.fact(*fact, Sensitivity::NotSensitive).map_err(shown)?;
    }
    let body = stating.rule("open", "member", Count::any(), Count::any()).and_then(Stating::declared).map_err(shown)?;
    Ok(Shelf::<Membership>::of(Uuid::nil()).declared("node", body).map_err(shown)?.1)
}

fn operation() -> Result<Version<unit::operations::Operation>, String> {
    // A step names an attribute for every parameter it reads, so the operation kind that names no attribute reads no parameter: it starts a
    // unit of the kind `account` with no fact.
    let steps = vec![Bound::start("unit", "account", &[]).map_err(shown)?];
    let body = unit::operations::Operation::declared(&[], action::operation::Operation::Start, steps, &[]).map_err(shown)?;
    Ok(Shelf::<unit::operations::Operation>::of(Uuid::nil()).declared("call", body).map_err(shown)?.1)
}

fn transaction() -> Result<Version<unit::transactions::Transaction>, String> {
    let body = unit::transactions::Transaction::allowing(&[unit::transactions::Effect::Fact], &[]).map_err(shown)?;
    Ok(Shelf::<unit::transactions::Transaction>::of(Uuid::nil()).declared("moves", body).map_err(shown)?.1)
}

fn said(got: &Result<(), Cause>) -> String {
    match got {
        Ok(()) => String::from("applied"),
        Err(cause) => format!("refused {cause:?} {}", cause.code()),
    }
}

fn want(got: &Result<(), Cause>, expected: Result<(), Cause>, what: &str) -> Result<(), String> {
    if *got == expected { Ok(()) } else { Err(format!("{what}: want {}, got {}", said(&expected), said(got))) }
}

/// The proof that declarations stand for `attributes`, the ones the version carried names: the typed door a carry is made through.
fn standing_declarations(attributes: &[Uuid]) -> Result<Vec<FactDeclaration>, String> {
    let any = StatedLimits::text(1, 1_048_576, engine::declaration::format::every());
    let declarations: Vec<FactDeclaration> = attributes.iter().map(|attribute| FactDeclaration::parse(&attribute.to_string(), &any).map_err(shown)).collect::<Result<_, _>>()?;
    Ok(declarations)
}

/// `version` as `project` declares it, through `Carried`, the attributes it names being `attributes`.
fn declared<B: Body>(project: Uuid, version: &Version<B>, attributes: &[Uuid]) -> Result<Carried, String> {
    Carried::declared(project, version, &standing_declarations(attributes)?).map_err(shown)
}

/// `version` as a wall moves to it, through `Carried`, the attributes it names being `attributes`: the project is a real wall on
/// Postgres that declares those attributes and then the version by an act of its own (design.md 4.7), and the move carries that act as
/// the project's wall sealed it, under the project's own id, which is returned with the act.
fn moved<B: Body>(version: &Version<B>, attributes: &[Uuid]) -> Result<(Uuid, Carried), String> {
    let (project, declaring) = support::project::project_declaring(&[version], attributes)?;
    Ok((project, Carried::moved(project, version, declaring, &standing_declarations(attributes)?).map_err(shown)?))
}

/// Both acts that carry a version, for one body whose carried names are `attributes`, and the project wall they are made under.
fn both<B: Body>(version: &Version<B>, attributes: &[Uuid]) -> Result<(Uuid, [Carried; 2]), String> {
    let (project, moved) = moved(version, attributes)?;
    Ok((project, [declared(project, version, attributes)?, moved]))
}

#[test]
fn correct_a_version_naming_only_declared_attributes_is_carried_by_both_acts() -> Result<(), String> {
    let (state, one, two) = (attribute(), attribute(), attribute());
    let held = [state, one, two];
    let acts = [both(&entity(state, &[one, two])?, &[state, one, two])?, both(&agent(state, &[one])?, &[state, one])?, both(&membership(state, &[two])?, &[state, two])?];
    for (wall, pair) in &acts {
        for carried in pair {
            want(&door(carried, *wall, &held), Ok(()), "a version of declared attributes")?;
        }
    }
    Ok(())
}

#[test]
fn enforced_an_entity_an_agent_and_a_membership_kind_of_an_undeclared_attribute_are_refused_jg056_by_both_acts() -> Result<(), String> {
    let (state, noted, other) = (attribute(), attribute(), attribute());
    let cases: [(&str, (Uuid, [Carried; 2])); 3] =
        [("entity", both(&entity(state, &[noted])?, &[state, noted])?), ("agent", both(&agent(state, &[noted])?, &[state, noted])?), ("membership", both(&membership(state, &[noted])?, &[state, noted])?)];
    for (class, (wall, carried)) in &cases {
        let wall = *wall;
        for act in carried {
            want(&door(act, wall, &[state]), Err(REFUSED), &format!("a {class} kind naming an undeclared fact attribute"))?;
            want(&door(act, wall, &[noted]), Err(REFUSED), &format!("a {class} kind naming an undeclared state attribute"))?;
            want(&door(act, wall, &[other]), Err(REFUSED), &format!("a {class} kind of attributes the wall declares none of"))?;
            want(&door(act, wall, &[state, noted]), Ok(()), &format!("a {class} kind once both are declared"))?;
        }
    }
    Ok(())
}

#[test]
fn enforced_an_operation_and_a_transaction_kind_name_no_attribute_so_the_wall_declares_nothing_for_them() -> Result<(), String> {
    let acts = [both(&operation()?, &[])?, both(&transaction()?, &[])?];
    for (wall, pair) in &acts {
        for carried in pair {
            want(&door(carried, *wall, &[]), Ok(()), "a kind that names no attribute")?;
        }
    }
    Ok(())
}

#[test]
fn atomic_a_refused_version_is_the_same_version_after_and_the_door_keeps_nothing() -> Result<(), String> {
    let (state, noted) = (attribute(), attribute());
    let (wall, carried) = moved(&entity(state, &[noted])?, &[state, noted])?;
    let before = carried.clone();
    want(&door(&carried, wall, &[state]), Err(REFUSED), "the refusal")?;
    if carried == before { Ok(()) } else { Err(String::from("the door changed the version it refused")) }
}

#[test]
fn audited_the_refusal_is_a_cause_with_its_code_jg056() -> Result<(), String> {
    let (state, noted) = (attribute(), attribute());
    let (wall, [declared, _moved]) = both(&entity(state, &[noted])?, &[state, noted])?;
    let got = door(&declared, wall, &[state]);
    match got {
        Err(cause) if cause.code() == "JG056" && cause == REFUSED => Ok(()),
        other => Err(format!("want refused JG056, got {}", said(&other))),
    }
}

#[test]
fn deterministic_the_same_version_and_declarations_give_the_same_outcome_each_time() -> Result<(), String> {
    let (state, noted) = (attribute(), attribute());
    let (wall, carried) = moved(&entity(state, &[noted])?, &[state, noted])?;
    let first = door(&carried, wall, &[state]);
    for _round in 0..20 {
        want(&door(&carried, wall, &[state]), first.clone(), "a repeat of the same check")?;
    }
    Ok(())
}

#[test]
fn isolated_another_walls_declaration_does_not_count() -> Result<(), String> {
    let (other, state, noted) = (id::issue(), attribute(), attribute());
    let (wall, carried) = moved(&entity(state, &[noted])?, &[state, noted])?;
    // The other wall declares both; the wall asked declares none of its own, so the rows it is given belong to another.
    let held = [state, noted];
    let others = terms(other, &held, &held)?;
    let got = door_with(&carried, &Terms::of(wall, Vec::new(), &std::collections::BTreeMap::new(), Vec::new(), &std::collections::BTreeMap::new()).map_err(shown)?);
    want(&got, Err(REFUSED), "the wall declares none")?;
    let rows: Vec<FactDeclarationRow<base::mark::Read>> = held
        .iter()
        .zip(1_i64..)
        .map(|(attribute, line)| FactDeclarationRow::stored(other, other, line, *attribute, &StatedLimits::text(1, 10, engine::declaration::format::every())))
        .collect::<Result<_, _>>()
        .map_err(shown)?;
    let crossed = door_with(&carried, &Terms::of(wall, rows.clone(), &std::collections::BTreeMap::new(), Vec::new(), &std::collections::BTreeMap::new()).map_err(shown)?);
    want(&crossed, Err(REFUSED), "declarations of another wall")?;
    let own = others.declares(state).map_err(shown);
    if own.is_ok() { Ok(()) } else { Err(String::from("the other wall's own terms stand for its own attributes")) }
}

#[test]
fn connected_the_attributes_a_version_names_are_its_state_then_its_facts_of_every_class_that_has_any() -> Result<(), String> {
    let (state, one, two) = (attribute(), attribute(), attribute());
    let row = |carried: &Carried| -> Result<Row<base::mark::Read>, String> { Ok(carried.row(id::issue(), id::issue())) };
    let named = |carried: &Carried| -> Result<Vec<Uuid>, String> { Ok(row(carried)?.held().named_attributes()) };
    let found = [
        named(&moved(&entity(state, &[one])?, &[state, one])?.1)?,
        named(&moved(&agent(state, &[one])?, &[state, one])?.1)?,
        named(&moved(&membership(state, &[one])?, &[state, one])?.1)?,
        named(&moved(&operation()?, &[])?.1)?,
        named(&moved(&transaction()?, &[])?.1)?,
    ];
    let expected: [Vec<Uuid>; 5] = [vec![state, one], vec![state, one], vec![state, one], Vec::new(), Vec::new()];
    if found == expected && two != one { Ok(()) } else { Err(format!("named {found:?}, expected {expected:?}")) }
}

#[test]
fn immutable_the_version_carried_states_the_same_six_facts_before_and_after_the_check() -> Result<(), String> {
    let (state, noted) = (attribute(), attribute());
    let (wall, [carried, _moved]) = both(&entity(state, &[noted])?, &[state, noted])?;
    let before = carried.facts().map_err(shown)?;
    let _refused = door(&carried, wall, &[state]);
    let _applied = door(&carried, wall, &[state, noted]);
    if before == carried.facts().map_err(shown)? { Ok(()) } else { Err(String::from("the check changed the facts the version states")) }
}

#[test]
fn ssot_the_walls_declarations_alone_decide_the_outcome_of_one_version() -> Result<(), String> {
    let (state, noted) = (attribute(), attribute());
    let (wall, carried) = moved(&entity(state, &[noted])?, &[state, noted])?;
    want(&door(&carried, wall, &[state]), Err(REFUSED), "without the declaration")?;
    want(&door(&carried, wall, &[state, noted]), Ok(()), "with the declaration, the one thing that changed")
}

#[test]
fn concurrent_eight_callers_of_one_check_get_one_outcome_each_in_20_rounds() -> Result<(), String> {
    let (state, noted) = (attribute(), attribute());
    let (wall, carried) = moved(&entity(state, &[noted])?, &[state, noted])?;
    for _round in 0..20 {
        let outcomes: Vec<Result<(), Cause>> = std::thread::scope(|scope| {
            let callers: Vec<_> = (0..8).map(|_caller| scope.spawn(|| door(&carried, wall, &[state]))).collect();
            callers.into_iter().map(|caller| match caller.join() {
                Ok(outcome) => outcome,
                Err(_panicked) => Err(UNBUILT),
            }).collect()
        });
        for got in &outcomes {
            want(got, Err(REFUSED), "a concurrent caller")?;
        }
    }
    Ok(())
}

/// Compile proof (bar 11): `Carried` is a plain value that any caller builds (`Carried::declared`, `Carried::moved`), and the writer's
/// call of `declared_in` is a call, not a type: no type of this crate holds "a version checked against the wall", so the program here
/// is the one that must compile, a caller making a carried version from a version alone. The refusal cannot be skipped by a caller
/// of the writer, since the writer is the only door that puts a version in force (`WallKinds` is replaced only by `Memory::keep_kinds`).
#[test]
fn compile_proof_a_carried_version_is_a_plain_value_any_caller_makes_and_its_check_is_the_writers() -> Result<(), String> {
    compile_proof::alone::all(
        "carried",
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/strict_carried/programs"),
        &std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("strict-carried-programs"),
        &[("own", "a-carried-version-is-made-by-any-caller-compiles.rs")],
        &compile_proof::alone::ENGINE,
    )
}

#[test]
fn load_a_kind_of_200_attributes_is_checked_whole() -> Result<(), String> {
    let state = attribute();
    let facts: Vec<Uuid> = (0..200).map(|_n| attribute()).collect();
    let (wall, carried) = moved(&entity(state, &facts)?, &[&[state][..], &facts[..]].concat())?;
    let mut declared = vec![state];
    declared.extend(facts.iter().copied());
    let started = std::time::Instant::now();
    want(&door(&carried, wall, &declared), Ok(()), "200 attributes all declared")?;
    let last_missing: Vec<Uuid> = declared.iter().copied().take(declared.len().saturating_sub(1)).collect();
    want(&door(&carried, wall, &last_missing), Err(REFUSED), "the 200th attribute undeclared")?;
    println!("load: a kind of 200 attributes checked twice in {:?}", started.elapsed());
    Ok(())
}
