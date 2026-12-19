//! The writer runs the checks a unit's kind owns on every act, for every unit the act starts or changes (founder, 2026-11-17: "kinds
//! must be enforced by the writer."; design.md section 6, step 5: "Unit checks: kind, type, limits, sides"): the start state, the
//! facts the kind describes, the rules it declares, and, for an operation called, its time guards against the act's time. Each good
//! case has its refusals beside it, each checked by its variant. No assert macro (clippy.toml): each check returns
//! `Result<(), String>`.

mod common;

use unit::records::Stateful;
use action::operation::Operation;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use common::{Lane, World, applied, denied, lane, ok, run, shown};
use engine::cause::Cause;
use engine::command::{Changing, Command, Declare, DeclaringCommand, FactAsk, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::kind_rules::refusal::Rule;
use engine::writer::{Clock, Writer};
use operators::refusal::Refusal as OperatorRefusal;
use operators::rule::{Holder, Operand, Operator, Rule as Guard};
use operators::value::Value;
use record::fact::Stance;
use unit::agent::Agent;
use unit::operations::{Operation as Kind, Bound};
use unit::membership::{Count, Direction, Membership, Stating};
use unit::records::{Entity, Sensitivity};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::{Body, Shelf, Startable, Version};
pub(crate) use fixture::shared::{number};
pub(crate) use fixture::carry::carry;

fn unit(refusal: KindRefusal) -> Cause {
    Cause::Kind(Rule::Unit(refusal))
}

/// The kind of the node a call begins: "open", holding members that are "active".
const NODE: &str = "node";

/// The attributes of the kinds the tests declare.
struct Names {
    state: Uuid,
    price: Uuid,
    asking: Uuid,
    stray: Uuid,
    account: Uuid,
}

impl Names {
    /// The proof that declarations stand for every attribute the checks' kinds name, the ones the scene declares.
    fn standing_declarations(&self) -> Result<Vec<FactDeclaration>, String> {
        let words = World::any_text();
        let declarations: Vec<FactDeclaration> = [self.state, self.price, self.asking, self.stray, self.account]
            .iter()
            .map(|attribute| FactDeclaration::parse(&attribute.to_string(), &words).map_err(shown))
            .collect::<Result<_, _>>()?;
        Ok(declarations)
    }

    fn new() -> Self {
        Self { state: base::id::issue(), price: base::id::issue(), asking: base::id::issue(), stray: base::id::issue(), account: base::id::issue() }
    }
}

/// A project that declares the kinds and a wall that holds them: the wall declares every attribute the kinds name (and a stray one no
/// kind describes), then moves to each kind version the project declared.
async fn holding<B: Body + Clone>(lane: &Lane, names: &Names, kinds: &[(&str, B)]) -> Result<(World, Writer, Vec<Version<B>>), String> {
    let mut world = World::generic();
    let (project, pwriter, defines) = lane.found_project(world.project_world(), Clock::System).await?;
    let writer = lane.found_under(&defines, &mut world, Clock::System).await?;
    let words = World::any_text();
    let numbers = StatedLimits::number(0, 1_000_000);
    let named = |mut declaring: DeclaringCommand| -> Result<DeclaringCommand, String> {
        for attribute in [names.state, names.account] {
            declaring = declaring.declaring(Declare::Fact(FactDeclaration::parse(&attribute.to_string(), &words).map_err(shown)?));
        }
        for attribute in [names.price, names.asking, names.stray] {
            declaring = declaring.declaring(Declare::Fact(FactDeclaration::parse(&attribute.to_string(), &numbers).map_err(shown)?));
        }
        Ok(declaring)
    };
    // The project declares every attribute the kinds name, the act that carries a kind version being judged by them (JG056).
    ok(pwriter.apply(named(project.declaring("declares the attributes the kinds name")?)?).await, "the project declares the attributes")?;
    ok(writer.apply(named(world.bootstrap()?)?).await, "the wall declares the attributes")?;
    let mut held = Vec::new();
    for (name, body) in kinds {
        let (_shelf, version) = Shelf::<B>::of(pwriter.wall()).declared(name, body.clone()).map_err(shown)?;
        let act = applied(pwriter.apply(carry(&project, &defines.defines(&version, &names.standing_declarations()?).map_err(shown)?)?).await, "the project declares a kind")?.transaction();
        let sealed = support::declared_by(&lane.walls, &pwriter, act, &common::sealer_of(pwriter.wall())).await?;
        ok(writer.apply(carry(&world, &engine::kind_rules::carried::Carried::moved(pwriter.wall(), &version, sealed, &names.standing_declarations()?).map_err(shown)?)?).await, "the wall moves to the kind")?;
        held.push(version);
    }
    let node = Membership::stating(names.state, Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["active"], Direction::Flat)
        .and_then(|stating| stating.rule("open", "active", Count::any(), Count::any()))
        .and_then(Stating::declared)
        .map_err(shown)?;
    let (_shelf, version) = Shelf::<Membership>::of(pwriter.wall()).declared(NODE, node).map_err(shown)?;
    let act = applied(pwriter.apply(carry(&project, &defines.defines(&version, &names.standing_declarations()?).map_err(shown)?)?).await, "the project declares the node kind")?.transaction();
    let sealed = support::declared_by(&lane.walls, &pwriter, act, &common::sealer_of(pwriter.wall())).await?;
    ok(writer.apply(carry(&world, &engine::kind_rules::carried::Carried::moved(pwriter.wall(), &version, sealed, &names.standing_declarations()?).map_err(shown)?)?).await, "the wall moves to the node kind")?;
    Ok((world, writer, held))
}

/// A start of a unit of the kind version `kind`, stating nothing yet: its kind and its two sides are the version's own.
fn starting<B: Startable>(kind: &Version<B>) -> Result<Starting, String> {
    Starting::of_version(kind).map_err(shown)
}

/// The first of the kind versions a wall held.
fn first<B>(kinds: &[Version<B>]) -> Result<&Version<B>, String> {
    kinds.first().ok_or_else(|| String::from("the wall holds no kind"))
}

fn start(world: &World, starting: Starting) -> Result<Command, String> {
    world.command("starts a unit", Vec::new()).map(|command| command.starting(starting))
}

/// A listing for sale: it states its price and what is asked, and the price must be below the asking.
fn listing(names: &Names) -> Result<Entity, String> {
    let below = Guard::declared(
        Operand::Fact { holder: Holder::Unit, attribute: names.price, fact_type: FactType::Number },
        Operator::LessThan,
        Operand::Fact { holder: Holder::Unit, attribute: names.asking, fact_type: FactType::Number },
    )
    .map_err(shown)?;
    Entity::new(names.state, "open", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|entity| entity.then("open", "sold"))
        .and_then(|entity| entity.with(names.price, Sensitivity::NotSensitive))
        .and_then(|entity| entity.with(names.asking, Sensitivity::NotSensitive))
        .and_then(|entity| entity.ruled(below))
        .map_err(shown)
}

#[test]
fn a_unit_starts_in_its_kinds_first_state_with_the_facts_it_describes_and_a_rule_it_breaks_is_refused() -> Result<(), String> {
    run(async {
        let lane = lane().await?;
        let names = Names::new();
        let (world, writer, kinds) = holding(&lane, &names, &[("listing", listing(&names)?)]).await?;
        let listed = |state: &str, price: i64, asking: i64| -> Result<Command, String> {
            start(&world, starting(first(&kinds)?)?.stating(text(names.state, state)?).stating(number(names.price, price)).stating(number(names.asking, asking)))
        };
        let _done = applied(writer.apply(listed("open", 5, 10)?).await, "a listing in its first state, its price below the asking")?;
        denied(writer.apply(listed("sold", 5, 10)?).await, unit(KindRefusal::StartStateWrong), "a unit starting in a later state")?;
        let stray = start(&world, starting(first(&kinds)?)?.stating(text(names.state, "open")?).stating(number(names.price, 5)).stating(number(names.asking, 10)).stating(number(names.stray, 1)))?;
        denied(writer.apply(stray).await, unit(KindRefusal::AttributeNotInKind), "a fact the kind does not describe")?;
        denied(writer.apply(listed("open", 10, 10)?).await, unit(KindRefusal::Operator(OperatorRefusal::MustBeLess)), "a price at the asking")?;
        denied(writer.apply(listed("open", 11, 10)?).await, unit(KindRefusal::Operator(OperatorRefusal::MustBeLess)), "a price above the asking")
    })
}

#[test]
fn a_change_of_a_unit_runs_the_checks_of_its_kind_too() -> Result<(), String> {
    run(async {
        let lane = lane().await?;
        let names = Names::new();
        let (world, writer, kinds) = holding(&lane, &names, &[("listing", listing(&names)?)]).await?;
        let first = starting(first(&kinds)?)?.stating(text(names.state, "open")?).stating(number(names.price, 5)).stating(number(names.asking, 10));
        let id = first.unit();
        let _started = applied(writer.apply(start(&world, first)?).await, "the listing")?;
        let change = |asks: Vec<FactAsk>| -> Result<Command, String> {
            let mut changing = Changing::new(id);
            for ask in asks {
                changing = changing.stating(ask);
            }
            Ok(world.command("changes the listing", Vec::new())?.changing(changing))
        };
        let _done = applied(writer.apply(change(vec![number(names.price, 9)])?).await, "a price still below the asking")?;
        denied(writer.apply(change(vec![number(names.price, 10)])?).await, unit(KindRefusal::Operator(OperatorRefusal::MustBeLess)), "a price raised to the asking")?;
        denied(writer.apply(change(vec![number(names.stray, 1)])?).await, unit(KindRefusal::AttributeNotInKind), "a fact the kind does not describe")
    })
}

#[test]
fn an_agent_states_only_the_facts_its_kind_describes() -> Result<(), String> {
    run(async {
        let lane = lane().await?;
        let names = Names::new();
        let account = Agent::new(names.state, "active", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?.with(names.account, Sensitivity::NotSensitive).map_err(shown)?;
        let (world, writer, kinds) = holding(&lane, &names, &[("account", account)]).await?;
        let _done = applied(writer.apply(start(&world, starting(first(&kinds)?)?.stating(text(names.state, "active")?).stating(text(names.account, "a name")?))?).await, "an agent stating a fact its kind describes")?;
        denied(writer.apply(start(&world, starting(first(&kinds)?)?.stating(text(names.state, "active")?).stating(text(names.account, "a name")?).stating(number(names.stray, 1)))?).await, unit(KindRefusal::AttributeNotInKind), "an agent stating a fact its kind does not describe")
    })
}

/// The operation kind that starts a unit in its kind's first state and places it in a node of its own, the parameter `name` the node's
/// state, guarded: the act's time is before `before`. The writer makes both from the steps.
fn guarded(names: &Names, before: i64) -> Result<Kind, String> {
    let steps = vec![Bound::start("unit", common::AGENT, &[]).map_err(shown)?, Bound::join(NODE, "unit", &[], &[(names.state, "name")]).map_err(shown)?];
    let guard = Guard::declared(Operand::ActTime, Operator::LessThan, Operand::Constant(FactValue::time(before).map(Value::fact).map_err(shown)?)).map_err(shown)?;
    Kind::declared(&[("name", unit::operations::ParameterType::Fact(FactType::Text))], Operation::Start, steps, &[]).map_err(shown)?.timed(guard).map_err(shown)
}

#[test]
fn a_call_after_its_operations_time_guard_is_refused_and_one_before_it_is_applied() -> Result<(), String> {
    run(async {
        let lane = lane().await?;
        let names = Names::new();
        // The act's time is the system clock's, in microseconds: the year 2100 is ahead of it and 1970 and a day is behind it.
        let (world, writer, _kinds) = holding(&lane, &names, &[("until 2100", guarded(&names, 4_102_444_800_000_000)?), ("until 1970", guarded(&names, 86_400_000_000)?)]).await?;
        // A call hands only its argument, the state the node begins in; the writer makes the unit and its node from the kind's steps.
        let call = |kind: &str| -> Result<Command, String> {
            world.command("calls the kind", Vec::new())?.calling(kind, 1, Operation::Start, &[("name", FactValue::text("open").map_err(shown)?)]).map_err(shown)
        };
        let _done = applied(writer.apply(call("until 2100")?).await, "a call before its guard's time")?;
        denied(writer.apply(call("until 1970")?).await, unit(KindRefusal::Operator(OperatorRefusal::MustBeLess)), "a call after its guard's time")
    })
}

/// A fact of a text, asked of a unit.
pub(crate) fn text(attribute: Uuid, held: &str) -> Result<FactAsk, String> {
    Ok(FactAsk::new(attribute, FactValue::text(held).map_err(shown)?, Stance::Assert))
}
