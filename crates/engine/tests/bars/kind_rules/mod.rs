//! The writer's judge of kinds (founder, 2026-11-17: "kinds must be enforced by the writer. speed first."), one run of each bar.
//! The judge is a function of the wall's kinds and an act's plan (`engine::kind_rules`). A kind version lives only as the sealed
//! act that carries it (the project declares it, a wall moves to it), so the stored form read back here is the six action facts
//! of such an act (`Carried`), and a declaration is applied as that act through the writer. Bar 13 (mutants) is not run until he
//! allows it. Bar 12 (compatibility): a new kind version judges later acts only.

use unit::records::Stateful;
use crate::common::{Failure, Lane, World, denied, ok, rows, run, triggers};
use fixture::ProjectWall;
use base::id::Uuid;
use base::mark::Read;
use engine::cause::Cause;
use engine::command::{Changing, Command, FactAsk, Starting};
use base::fact::FactValue;
use record::fact::Stance;
use unit::records::Sensitivity;
use engine::kind_rules::act_plan::{ActPlan, Block, Under};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::{Act, Carried};
use engine::kind_rules::kinds::WallKinds;
use engine::kind_rules::refusal::Rule;
use engine::kind_rules::row::Declaration;
use engine::outcome::Outcome;
use engine::writer::{Clock, Writer};
use record::value::{Permit, Sides};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::Barrier;
use unit::membership::{Count, Direction, Membership, Node, Stating};
use unit::records::Entity;
use unit::shelf::{Body, Shelf, Version};
use engine::kind_rules::kinds::HeldKind;

/// The copy of the writer's one call: the act's plan judged against the wall's kinds, after the act is decided.
fn enforce(kinds: &WallKinds, plan: &ActPlan) -> Result<(), Cause> {
    kinds.judge(plan)
}

fn refused_with(got: Result<(), Cause>, rule: &Rule) -> Result<(), Failure> {
    match got {
        Err(Cause::Kind(found)) if found == *rule && Cause::Kind(rule.clone()).code() == rule.code() => Ok(()),
        other => Err(Failure::unrefused(rule, &other)),
    }
}

fn allowed(got: Result<(), Cause>, what: &str) -> Result<(), Failure> {
    got.map_err(|cause| Failure::from(cause).within(what))
}

/// The ids a wall's kinds and acts name.
struct Kit {
    wall: Uuid,
    state: Uuid,
    gold: Uuid,
    silver: Uuid,
}

impl Kit {
    fn new() -> Self {
        Self { wall: base::id::issue(), state: base::id::issue(), gold: base::id::issue(), silver: base::id::issue() }
    }

    /// The ids of a wall founded with `world`: the state its kinds name is the attribute the world's founding act declared.
    /// The proof that a declaration stands for the state attribute this kit's kinds name.
    fn standing_declarations(&self) -> Result<Vec<FactDeclaration>, Failure> {
        Ok(vec![FactDeclaration::parse(&self.state.to_string(), &World::any_text())?])
    }

    fn in_world(world: &World) -> Self {
        Self { state: world.state_attribute(), ..Self::new() }
    }

    fn fact_record(&self, closing: bool) -> Result<Entity, Failure> {
        let open = Entity::new(self.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)?;
        if closing { Ok(open.then("open", "closed")?) } else { Ok(open) }
    }

    fn value_record(&self) -> Result<Entity, Failure> {
        Ok(self.fact_record(true)?.valued(Sides::declare(Permit::Allowed, Permit::Allowed)).measuring(self.gold)?)
    }

    fn membership(&self) -> Result<Membership, Failure> {
        Self::ring_design(self.state)
    }

    /// The design the old call `Membership::designed(3, 3, 2, 2, Flat)` stated: every node holds exactly 2 members and every member is in
    /// exactly 2 nodes, in the one state of each side.
    fn ring_design(state: Uuid) -> Result<Membership, Failure> {
        Ok(Membership::stating(state, Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["member"], Direction::Flat)
            .and_then(|stating| stating.rule("open", "member", Count::between(2, 2)?, Count::between(2, 2)?))
            .and_then(Stating::declared)?)
    }

    fn version<B: Body>(shelf: &Shelf<B>, name: &str, body: B) -> Result<(Shelf<B>, Version<B>), Failure> {
        Ok(shelf.declared(name, body)?)
    }

    fn row<B: Body>(&self, version: &Version<B>) -> Result<Declaration, Failure> {
        Ok(Declaration::of(self.wall, base::id::issue(), engine::kind_rules::kinds::Held::stored(version.class().number(), version.name(), version.version(), &version.encoded())?))
    }

    /// The wall's kinds: a fact record "task" (open to closed), a value record "purse" (gold), a membership "ring" (3 members in 3
    /// nodes, 2 each).
    fn kinds(&self) -> Result<WallKinds, Failure> {
        let kinds = WallKinds::of(self.wall);
        let (_shelf, task) = Self::version(&Shelf::<Entity>::of(self.wall), "task", self.fact_record(true)?)?;
        let (_shelf, purse) = Self::version(&Shelf::<Entity>::of(self.wall), "purse", self.value_record()?)?;
        let (_shelf, ring) = Self::version(&Shelf::<Membership>::of(self.wall), "ring", self.membership()?)?;
        let kinds = kinds.declared(&self.row(&task)?)?;
        let kinds = kinds.declared(&self.row(&purse)?)?;
        Ok(kinds.declared(&self.row(&ring)?)?)
    }

    fn ring_of(nodes: &[&[Uuid]]) -> Result<Block, Failure> {
        let held: BTreeMap<Uuid, Node> =
            nodes.iter().map(|members| (base::id::issue(), members.iter().fold(Node::in_state("open"), |node, member| node.with(*member, "task", "member")))).collect();
        Ok(Block::of(Under::of("ring", 1)?, held, BTreeMap::new()))
    }
}

fn three() -> [Uuid; 3] {
    [base::id::issue(), base::id::issue(), base::id::issue()]
}

// ---- correct (bar 5): each rule with its good case beside its refusal case ----

#[test]
fn correct_a_state_step_the_kind_names_is_allowed_and_one_it_does_not_is_refused_jg1250() -> Result<(), Failure> {
    let kit = Kit::new();
    let kinds = kit.kinds()?;
    let unit = base::id::issue();
    let task = Under::of("task", 1)?;
    let plan = |from: &str, to: &str| ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).unit(unit, task.clone()).step(unit, from, to);
    allowed(enforce(&kinds, &plan("open", "closed")), "open to closed")?;
    refused_with(enforce(&kinds, &plan("closed", "open")), &Rule::StateStepNotAllowed)?;
    refused_with(enforce(&kinds, &plan("open", "lost")), &Rule::StateStepNotAllowed)?;
    if Rule::StateStepNotAllowed.code() == "JG1250" { Ok(()) } else { Err(Failure::unequal("the rule's code", "JG1250", Rule::StateStepNotAllowed.code())) }
}

#[test]
fn correct_the_legs_of_a_value_record_sum_to_zero_in_each_of_its_measures_jg1251() -> Result<(), Failure> {
    let kit = Kit::new();
    let kinds = kit.kinds()?;
    let (one, two) = (base::id::issue(), base::id::issue());
    let purse = Under::of("purse", 1)?;
    let both = |plan: ActPlan| plan.unit(one, purse.clone()).unit(two, purse.clone());
    allowed(enforce(&kinds, &both(ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0)).leg(one, kit.gold, -5).leg(two, kit.gold, 5)), "balanced legs")?;
    refused_with(enforce(&kinds, &both(ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0)).leg(one, kit.gold, -5).leg(two, kit.gold, 4)), &Rule::LegsNotBalanced)?;
    refused_with(enforce(&kinds, &both(ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0)).leg(one, kit.gold, -5)), &Rule::LegsNotBalanced)?;
    refused_with(enforce(&kinds, &both(ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0)).leg(one, kit.silver, -5).leg(two, kit.silver, 5)), &Rule::Unit(unit::refusal::Refusal::MeasureNotInKind))
}

#[test]
fn correct_the_nodes_of_a_membership_hold_the_exact_counts_of_its_design_jg1252() -> Result<(), Failure> {
    let kit = Kit::new();
    let kinds = kit.kinds()?;
    let [a, b, c] = three();
    allowed(enforce(&kinds, &ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).block(Kit::ring_of(&[&[a, b], &[b, c], &[a, c]])?)), "the design held")?;
    refused_with(enforce(&kinds, &ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).block(Kit::ring_of(&[&[a, b], &[b, c]])?)), &Rule::Unit(unit::refusal::Refusal::MemberDegreeWrong))?;
    refused_with(enforce(&kinds, &ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).block(Kit::ring_of(&[&[a, b], &[b, c], &[a, b, c]])?)), &Rule::Unit(unit::refusal::Refusal::NodeSizeWrong))?;
    refused_with(enforce(&kinds, &ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).block(Kit::ring_of(&[&[a, b], &[a, b], &[a, b]])?)), &Rule::Unit(unit::refusal::Refusal::MemberDegreeWrong))
}

#[test]
fn correct_a_unit_of_no_kind_in_force_is_refused_and_a_unit_of_none_is_not_judged_jg1253() -> Result<(), Failure> {
    let kit = Kit::new();
    let kinds = kit.kinds()?;
    let unit = base::id::issue();
    allowed(enforce(&kinds, &ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0)), "a unit under no kind")?;
    allowed(enforce(&kinds, &ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).unit(unit, Under::of("task", 1)?)), "a unit under a kind in force")?;
    refused_with(enforce(&kinds, &ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).unit(unit, Under::of("never declared", 1)?)), &Rule::UnitOfNoKindInForce)?;
    refused_with(enforce(&kinds, &ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).unit(unit, Under::of("task", 2)?)), &Rule::UnitOfNoKindInForce)?;
    // A pin names no version below one: the record's own door refuses it before any act is judged (JG306).
    refused_with(Under::of("", 0).map(|_pin| ()).map_err(Rule::from).map_err(Cause::Kind), &Rule::Unit(unit::refusal::Refusal::Record(record::refusal::Refusal::VersionBelowOne)))?;
    let [a, b, c] = three();
    let wrong_class = Block::of(Under::of("task", 1)?, BTreeMap::from([(base::id::issue(), Node::in_state("open").with(a, "task", "member").with(b, "task", "member").with(c, "task", "member"))]), BTreeMap::new());
    refused_with(enforce(&kinds, &ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).block(wrong_class)), &Rule::UnitOfNoKindInForce)
}

#[test]
fn correct_a_kind_version_is_the_next_of_its_kind_of_its_class_with_a_body_its_class_reads() -> Result<(), Failure> {
    let kit = Kit::new();
    let kinds = kit.kinds()?;
    let (shelf, one) = Kit::version(&Shelf::<Entity>::of(kit.wall), "task", kit.fact_record(true)?)?;
    let (shelf, two) = Kit::version(&shelf, "task", kit.fact_record(false)?)?;
    let (_shelf, three_) = Kit::version(&shelf, "task", kit.fact_record(true)?)?;
    let attempt = |row: &Declaration| kinds.declared(row).map(|_next| ());
    let as_cause = |got: Result<(), Rule>| got.map_err(Cause::Kind);
    refused_with(as_cause(attempt(&kit.row(&one)?)), &Rule::VersionRepeated)?;
    allowed(as_cause(attempt(&kit.row(&two)?)), "version 2")?;
    refused_with(as_cause(attempt(&kit.row(&three_)?)), &Rule::VersionNotNext)?;
    let (_shelf, purse_as_task) = Kit::version(&Shelf::<Membership>::of(kit.wall), "task", kit.membership()?)?;
    refused_with(as_cause(attempt(&kit.row(&purse_as_task)?)), &Rule::ClassChanged)?;
    refused_with(as_cause(engine::kind_rules::kinds::Held::stored(1, "x", 1, b"cut").map(|_held| ())), &Rule::Unit(unit::refusal::Refusal::Unit(base::refusal::Refusal::BodyMalformed)))?;
    refused_with(as_cause(engine::kind_rules::kinds::Held::stored(99, "x", 1, b"").map(|_held| ())), &Rule::Unit(unit::refusal::Refusal::ClassUnknown))?;
    let skipping = Declaration::of(kit.wall, base::id::issue(), engine::kind_rules::kinds::Held::stored(one.class().number(), "fresh", 2, &one.encoded())?);
    refused_with(as_cause(kinds.declared(&skipping).map(|_next| ())), &Rule::VersionNotNext)
}

// ---- deterministic (bar 2), ssot (bar 3), compatibility (bar 12), load (bar 14), private (bar 15) ----

#[test]
fn deterministic_the_same_kinds_and_plan_give_the_same_answer_and_the_kinds_rebuild_in_any_order() -> Result<(), Failure> {
    let kit = Kit::new();
    let (shelf, one) = Kit::version(&Shelf::<Entity>::of(kit.wall), "task", kit.fact_record(true)?)?;
    let (shelf, two) = Kit::version(&shelf, "task", kit.fact_record(false)?)?;
    let (_shelf, three_) = Kit::version(&shelf, "task", kit.fact_record(true)?)?;
    let rows = [kit.row(&three_)?, kit.row(&one)?, kit.row(&two)?];
    let reversed = [kit.row(&two)?, kit.row(&three_)?, kit.row(&one)?];
    let first = WallKinds::restored(kit.wall, &rows)?;
    let second = WallKinds::restored(kit.wall, &reversed)?;
    if first != second || first.in_force("task").map(engine::kind_rules::kinds::Held::version) != Some(3) {
        return Err(Failure::unequal("the kinds rebuilt from the rows in another order, task at version 3", &first, &second));
    }
    let unit = base::id::issue();
    let plan = ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).unit(unit, Under::of("task", 1)?).step(unit, "open", "closed");
    let answers: Vec<Result<(), Cause>> = (0_i32..50_i32).map(|_each| enforce(&first, &plan)).collect();
    let first = answers.first();
    if answers.iter().all(|each| Some(each) == first) { Ok(()) } else { Err(Failure::unequal("the answers of one plan, one", &first, &answers)) }
}

#[test]
fn compatibility_a_new_kind_version_judges_later_acts_only() -> Result<(), Failure> {
    let kit = Kit::new();
    let (shelf, one) = Kit::version(&Shelf::<Entity>::of(kit.wall), "task", kit.fact_record(true)?)?;
    let (_shelf, two) = Kit::version(&shelf, "task", kit.fact_record(false)?)?;
    let before = WallKinds::of(kit.wall).declared(&kit.row(&one)?)?;
    let after = before.declared(&kit.row(&two)?)?;
    let unit = base::id::issue();
    let plan = ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).unit(unit, Under::of("task", 1)?).step(unit, "open", "closed");
    allowed(enforce(&before, &plan), "the act under version 1")?;
    // The kinds before the declaration are as they were: the version in force there is still 1, and its answer is the same.
    if before.in_force("task").map(engine::kind_rules::kinds::Held::version) != Some(1) {
        return Err(Failure::unequal("the version in force in the kinds held before the declaration", &1, &before));
    }
    allowed(enforce(&before, &plan), "the same act, judged again under version 1")?;
    refused_with(enforce(&after, &plan), &Rule::StateStepNotAllowed)
}

#[test]
fn load_time_per_judged_act() -> Result<(), Failure> {
    const ACTS: u32 = 100_000;
    let kit = Kit::new();
    let kinds = kit.kinds()?;
    let (one, two, unit) = (base::id::issue(), base::id::issue(), base::id::issue());
    let [a, b, c] = three();
    let plan = ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0)
        .unit(unit, Under::of("task", 1)?)
        .step(unit, "open", "closed")
        .unit(one, Under::of("purse", 1)?)
        .unit(two, Under::of("purse", 1)?)
        .leg(one, kit.gold, -3)
        .leg(two, kit.gold, 3)
        .block(Kit::ring_of(&[&[a, b], &[b, c], &[a, c]])?);
    let started = std::time::Instant::now();
    for _each in 0..ACTS {
        allowed(enforce(&kinds, &plan), "a judged act")?;
    }
    let nanos = started.elapsed().as_nanos();
    let per_act = nanos.checked_div(u128::from(ACTS)).ok_or(Failure::overflow("the time an act took"))?;
    support::say!("load: {ACTS} judged acts (one step, two legs, one block of three nodes), {nanos} ns in all, {per_act} ns per act (build with --release for the figure that counts)");
    Ok(())
}

#[test]
fn private_a_kind_declaration_holds_no_value_of_a_person() -> Result<(), Failure> {
    // A kind version is carried by the six facts of one act, each an id, a name, a number or the body; no fact of a person.
    let kit = Kit::new();
    let (_shelf, task) = Kit::version(&Shelf::<Entity>::of(kit.wall), "task", kit.fact_record(true)?)?;
    let carried = Carried::declared(kit.wall, &task, &kit.standing_declarations()?)?.facts()?;
    let held = carried.len();
    if held == 6 { Ok(()) } else { Err(Failure::unequal("the facts the carried version states: a fact beyond the six would hold personal data", &6, &held)) }
}

#[test]
fn audited_every_cause_has_its_code_and_its_number_and_reads_back_as_itself() -> Result<(), Failure> {
    let all = [
        (Rule::StateStepNotAllowed, "JG1250"),
        (Rule::LegsNotBalanced, "JG1251"),
        (Rule::UnitOfNoKindInForce, "JG1253"),
        (Rule::VersionRepeated, "JG1254"),
        (Rule::VersionNotNext, "JG1255"),
        (Rule::ClassChanged, "JG1256"),
        (Rule::BodyMalformed, "JG1257"),
        (Rule::UnitWithoutKind, "JG1258"),
    ];
    for (rule, code) in all {
        let cause = Cause::Kind(rule.clone());
        let back = <Cause as base::Passed>::from_passage(&base::Passed::passage(&cause), cause.number())?;
        if cause.code() != code || back != cause {
            return Err(Failure::unequal("a cause's code, and the cause read back from its number", &(code, &cause), &(cause.code(), &back)));
        }
    }
    Ok(())
}

// ---- the stored declaration, on a database of its own ----

async fn wall() -> Result<(Lane, World, Writer, ProjectWall), Failure> {
    let lane = crate::common::lane().await?;
    let (world, writer, defines) = lane.found_project(World::mounting(), Clock::System).await?;
    Ok((lane, world, writer, defines))
}

/// The act that carries `carried` on the wall of `world`.
fn carrying(world: &World, carried: &Carried, reason: &str) -> Result<Command, Failure> {
    let mut command = world.command(reason, Vec::new())?;
    for fact in carried.facts()? {
        command = command.action_stating(fact);
    }
    Ok(command)
}

/// The act of the wall that declares `version` as its own project: kept when applied, or the rule that refused it.
async fn declare<B: Body>(world: &World, writer: &Writer, defines: &ProjectWall, version: &Version<B>) -> Result<Declared, Failure> {
    let command = carrying(world, &defines.defines(version, &world.covers()?)?, "declares a kind version")?;
    declared(writer.apply(command).await?)
}

/// What came of an act that declares a kind version.
#[derive(Debug)]
enum Declared {
    Kept(Uuid),
    Refused(Cause),
}

fn declared(outcome: Outcome) -> Result<Declared, Failure> {
    match outcome {
        Outcome::Applied(done) => Ok(Declared::Kept(done.transaction())),
        Outcome::Refused(done) => Ok(Declared::Refused(done.cause())),
        Outcome::Repeated(done) => Ok(Declared::Refused(done.cause())),
        Outcome::Unproven(refusal) => Err(Failure::from(refusal).within("an act unproven")),
    }
}

/// The kind versions the sealed acts of the wall carry, read back from the action facts rows, each with the action that carried it.
async fn stored(lane: &Lane, writer: &Writer) -> Result<Vec<Declaration<Read>>, Failure> {
    let facts: Vec<action::fact::Row<'static, Read>> = rows(&lane.walls, writer, store::action::fact::Column::Table).await?;
    let acts: Vec<action::Row<Read>> = rows(&lane.walls, writer, store::action::Column::Table).await?;
    let mut by_action: BTreeMap<Uuid, BTreeMap<Uuid, FactValue>> = BTreeMap::new();
    for fact in facts.iter().filter(|fact| Carried::owns(fact.fact().attribute())) {
        let _before = by_action.entry(fact.action()).or_default().insert(fact.fact().attribute(), fact.fact().value().clone());
    }
    let mut found = Vec::new();
    for (action, held) in &by_action {
        let tx = acts.iter().find(|row| row.id() == *action).map(action::Row::transaction).ok_or_else(|| Failure::missing("action row of the carrying act", action))?;
        let restored = Carried::stored(writer.wall(), tx, held.iter().map(|(attribute, value)| (*attribute, value)))?;
        // The kinds the test declared: the project's founding declares the agent kind (design.md 4.7), which no test declares.
        if restored.act() == Act::Declared && restored.row().name() != fixture::world::AGENT {
            found.push(restored.into_row());
        }
    }
    Ok(found)
}

fn kept(declared: Declared) -> Result<Uuid, Failure> {
    match declared {
        Declared::Kept(act) => Ok(act),
        Declared::Refused(cause) => Err(Failure::from(cause)),
    }
}

fn kept_only(declared: Declared) -> Result<(), Failure> {
    kept(declared).map(|_act| ())
}

fn refused_declaration(declared: Declared, rule: &Rule) -> Result<(), Failure> {
    match declared {
        Declared::Refused(Cause::Kind(found)) if found == *rule => Ok(()),
        other @ (Declared::Kept(_) | Declared::Refused(_)) => Err(Failure::unrefused(rule, &other)),
    }
}

/// The kinds in force on the wall as its stored declarations rebuild them.
async fn rebuilt(lane: &Lane, writer: &Writer) -> Result<WallKinds, Failure> {
    Ok(WallKinds::restored(writer.wall(), &stored(lane, writer).await?)?)
}

#[test]
fn immutable_a_new_kind_version_is_a_new_row_and_the_rows_before_it_stay_as_they_were() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, defines) = wall().await?;
        let kit = Kit::in_world(&world);
        let (shelf, one) = Kit::version(&Shelf::<Entity>::of(writer.wall()), "task", kit.fact_record(true)?)?;
        let (_shelf, two) = Kit::version(&shelf, "task", kit.fact_record(false)?)?;
        kept_only(declare(&world, &writer, &defines, &one).await?)?;
        let before = stored(&lane, &writer).await?;
        kept_only(declare(&world, &writer, &defines, &two).await?)?;
        let after = stored(&lane, &writer).await?;
        if before.len() == 1 && after.len() == 2 && before.iter().all(|row| after.contains(row)) { Ok(()) } else { Err(Failure::unequal("the rows before and after the second version, one more and every row before kept", &before, &after)) }
    })
}

#[test]
fn ssot_the_kinds_in_force_are_what_the_stored_declarations_rebuild() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, defines) = wall().await?;
        let kit = Kit::in_world(&world);
        let (shelf, one) = Kit::version(&Shelf::<Entity>::of(writer.wall()), "task", kit.fact_record(true)?)?;
        let (_shelf, two) = Kit::version(&shelf, "task", kit.fact_record(false)?)?;
        let (_shelf, ring) = Kit::version(&Shelf::<Membership>::of(writer.wall()), "ring", kit.membership()?)?;
        kept_only(declare(&world, &writer, &defines, &one).await?)?;
        kept_only(declare(&world, &writer, &defines, &two).await?)?;
        kept_only(declare(&world, &writer, &defines, &ring).await?)?;
        let kinds = rebuilt(&lane, &writer).await?;
        let held = (kinds.in_force("task").map(engine::kind_rules::kinds::Held::version), kinds.in_force("ring").map(engine::kind_rules::kinds::Held::version));
        if held == (Some(2), Some(1)) && kinds.len() == 2 { Ok(()) } else { Err(Failure::unequal("the versions of task and ring the declarations rebuild, and the count of kinds", &((Some(2_i32), Some(1_i32)), 2_i32), &(held, kinds.len()))) }
    })
}

#[test]
fn connected_a_declaration_names_the_act_that_made_it_and_an_act_under_no_kind_in_force_is_refused() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, defines) = wall().await?;
        let kit = Kit::in_world(&world);
        let (_shelf, one) = Kit::version(&Shelf::<Entity>::of(writer.wall()), "task", kit.fact_record(true)?)?;
        let act = kept(declare(&world, &writer, &defines, &one).await?)?;
        let kinds = rebuilt(&lane, &writer).await?;
        let row = stored(&lane, &writer).await?;
        if row.first().map(Declaration::tx) != Some(act) {
            return Err(Failure::unequal("the act the declaration names", &act, &row));
        }
        refused_with(enforce(&kinds, &ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).unit(base::id::issue(), Under::of("ghost", 1)?)), &Rule::UnitOfNoKindInForce)
    })
}

#[test]
fn enforced_a_repeated_version_is_refused_by_the_judge_and_nothing_is_written() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, defines) = wall().await?;
        let kit = Kit::in_world(&world);
        let (_shelf, one) = Kit::version(&Shelf::<Entity>::of(writer.wall()), "task", kit.fact_record(true)?)?;
        kept_only(declare(&world, &writer, &defines, &one).await?)?;
        // The judge: the second declaration of version 1 is refused with JG1254 before any row.
        refused_declaration(declare(&world, &writer, &defines, &one).await?, &Rule::VersionRepeated)?;
        let left = stored(&lane, &writer).await?;
        if left.len() == 1 { Ok(()) } else { Err(Failure::unequal("the declarations after a refused one", &1_i32, &left)) }
    })
}

#[test]
fn atomic_a_refused_declaration_writes_no_row() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, defines) = wall().await?;
        let kit = Kit::in_world(&world);
        let (shelf, one) = Kit::version(&Shelf::<Entity>::of(writer.wall()), "task", kit.fact_record(true)?)?;
        let (shelf, _two) = Kit::version(&shelf, "task", kit.fact_record(false)?)?;
        let (_shelf, three_) = Kit::version(&shelf, "task", kit.fact_record(true)?)?;
        kept_only(declare(&world, &writer, &defines, &one).await?)?;
        let before = stored(&lane, &writer).await?;
        refused_declaration(declare(&world, &writer, &defines, &three_).await?, &Rule::VersionNotNext)?;
        let after = stored(&lane, &writer).await?;
        if after == before { Ok(()) } else { Err(Failure::unequal("the declarations after a refused one", &before, &after)) }
    })
}

#[test]
fn isolated_one_walls_kinds_are_not_seen_by_another_wall() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, defines) = wall().await?;
        let (other, second, defines_other) = lane.found_project(World::mounting(), Clock::System).await?;
        let kit = Kit::in_world(&world);
        let (_shelf, one) = Kit::version(&Shelf::<Entity>::of(writer.wall()), "task", kit.fact_record(true)?)?;
        kept_only(declare(&world, &writer, &defines, &one).await?)?;
        let elsewhere = stored(&lane, &second).await?;
        if !elsewhere.is_empty() {
            return Err(Failure::unequal("the declarations another wall reads", "none", &elsewhere));
        }
        let (_shelf, again) = Kit::version(&Shelf::<Entity>::of(second.wall()), "task", kit.fact_record(true)?)?;
        kept_only(declare(&other, &second, &defines_other, &again).await?)?;
        let (here, there) = (stored(&lane, &writer).await?, stored(&lane, &second).await?);
        if here.len() == 1 && there.len() == 1 { Ok(()) } else { Err(Failure::unequal("the declarations each wall holds, its own one", &(1_i32, 1_i32), &(&here, &there))) }
    })
}

#[test]
fn concurrent_two_declarations_of_one_version_give_one_row_and_one_refusal_in_twenty_repeats() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, defines) = wall().await?;
        let kit = Kit::in_world(&world);
        for each in 0_i32..20_i32 {
            let (_shelf, version) = Kit::version(&Shelf::<Entity>::of(writer.wall()), &format!("task {each}"), kit.fact_record(true)?)?;
            let barrier = Arc::new(Barrier::new(2));
            let mut tasks = Vec::new();
            for _caller in 0_i32..2_i32 {
                let command = carrying(&world, &defines.defines(&version, &world.covers()?)?, "declares a kind version")?;
                let (writer, barrier) = (writer.clone(), Arc::clone(&barrier));
                tasks.push(tokio::spawn(async move {
                    let _wait = barrier.wait().await;
                    writer.apply(command).await
                }));
            }
            let mut kept_count = 0_i32;
            let mut refused_count = 0_i32;
            for task in tasks {
                match declared(task.await??)? {
                    Declared::Kept(_act) => kept_count += 1_i32,
                    Declared::Refused(Cause::Kind(Rule::VersionRepeated)) => refused_count += 1_i32,
                    Declared::Refused(other) => return Err(Failure::unrefused(&Rule::VersionRepeated, &other).within(&("repeat", each))),
                }
            }
            if (kept_count, refused_count) != (1_i32, 1_i32) {
                return Err(Failure::unequal("the declarations kept and refused", &(1, 1), &(kept_count, refused_count)).within(&("repeat", each)));
            }
        }
        let left = stored(&lane, &writer).await?;
        if left.len() == 20 { Ok(()) } else { Err(Failure::unequal("the declarations held, one of each repeat", &20_i32, &left)) }
    })
}

#[test]
fn audited_a_declaration_shows_its_act_its_reason_and_the_agent_the_origin_proved() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, defines) = wall().await?;
        let kit = Kit::in_world(&world);
        let (_shelf, one) = Kit::version(&Shelf::<Entity>::of(writer.wall()), "task", kit.fact_record(true)?)?;
        let act = kept(declare(&world, &writer, &defines, &one).await?)?;
        let row = stored(&lane, &writer).await?.into_iter().next().ok_or_else(|| Failure::missing("declaration of the act", &act))?;
        let headers: Vec<transaction::Header<Cause, Read>> = rows(&lane.walls, &writer, store::transaction::Column::Table).await?;
        let header = headers.iter().find(|header| header.id() == act).ok_or_else(|| Failure::missing("transaction the declaration wrote", &act))?;
        let held = triggers(&lane.walls, &writer).await?;
        let trigger = held.iter().find(|trigger| trigger.id() == header.trigger()).ok_or_else(|| Failure::missing("trigger the act names", &header.trigger()))?;
        if row.tx() == header.id() && !header.reason().is_empty() && trigger.agent() == world.agent { Ok(()) } else { Err(Failure::unequal("the declaration's transaction and agent, with a reason that is not empty", &(header.id(), world.agent), &(row.tx(), trigger.agent(), header.reason()))) }
    })
}

// ---- the writer enforces the kinds of its wall (founder, 2026-11-17: "kinds must be enforced by the writer.") ----

/// A wall under a project, that has declared the attribute units state their state by, and holds the kind "task" (open to closed) in
/// force: the project declares it, and the wall moves to it carrying the project's sealed act.
async fn enforced() -> Result<(Lane, World, Writer), Failure> {
    let (lane, project, pwriter, defines) = wall().await?;
    let (_shelf, task) = Kit::version(&Shelf::<Entity>::of(pwriter.wall()), "task", closing_task(&project)?)?;
    let act = kept(declare(&project, &pwriter, &defines, &task).await?)?;
    let sealed = support::declared_by(&lane.walls, &pwriter, act, &support::project::sealer_of(pwriter.wall())).await?;
    let mut world = World::mounting();
    world.attribute = project.attribute;
    world.measure = project.measure;
    let writer = lane.found_under(&defines, &mut world, Clock::System).await?;
    let declaring = world.bootstrap()?;
    ok(writer.apply(declaring).await, "the world's attribute and measure declared")?;
    ok(writer.apply(world.carrying_sealed(&task, sealed, &world.covers()?, "moves to the kind task")?).await, "the wall moves to the kind task")?;
    Ok((lane, world, writer))
}

/// The body of the kind "task" the wall of `world` holds: open to closed, the world's attribute its state.
fn closing_task(world: &World) -> Result<Entity, Failure> {
    Ok(Entity::new(world.attribute, "open", Sensitivity::NotSensitive, unit::access::Access::Open)?.then("open", "closed")?)
}

fn pinned_start(world: &World, state: &str) -> Result<Starting, Failure> {
    let (_shelf, task) = Shelf::<Entity>::of(base::id::issue()).declared("task", closing_task(world)?)?;
    Ok(Starting::of_version(&task)?.stating(FactAsk::new(world.attribute, FactValue::text(state)?, Stance::Assert)))
}

#[test]
fn enforced_the_writer_refuses_a_step_its_units_kind_does_not_name_with_jg1250() -> Result<(), Failure> {
    run(async {
        let (_lane, world, writer) = enforced().await?;
        let start = pinned_start(&world, "open")?;
        let unit = start.unit();
        ok(writer.apply(world.starts(&start)?).await, "a unit of the kind starts")?;
        let step = |state: &str| -> Result<_, Failure> { Ok(world.command("moves the unit", Vec::new())?.changing(Changing::new(unit).stating(FactAsk::new(world.attribute, FactValue::text(state)?, Stance::Assert)))) };
        ok(writer.apply(step("closed")?).await, "open to closed, a step the kind names")?;
        denied(writer.apply(step("open")?).await, &Cause::Kind(Rule::StateStepNotAllowed), "closed to open, a step the kind does not name")
    })
}
