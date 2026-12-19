//! Adversarial (2026-11-15), the writer's decisions and the rows it reads for them (design.md section 8: "Decisions read
//! memory, never the database."; founder-rulings.md#hash-and-seal, "B": "Decisions read memory (design.md section 8), so a
//! tampered row is never used"; section 1, principle 3: "Enforced means a bypass has no effect"). Each test takes out, around
//! the engine, one row a later decision of the running writer needs, and asks the engine for what the row's absence would
//! allow. Its good case stands beside it: the same command, before the row is taken out, is refused with the code the test
//! asserts after. A taking out needs no wall key, so no tag stands in its way; the database's own references are dropped
//! first when one refuses it, as a superuser can.

use crate::common::{Mounting as _, World, applied, denied, ok, one, rows, run, shown};
use crate::tamper::{Attacker, Landed};
use action::Row as ActionRow;
use base::fact::FactValue;
use base::id::{self, Uuid};
use base::mark::Read;
use store::trigger::key::EndColumn;
use trigger::key::{KeyEndRow, KeyNamed, OriginKey};
use trigger::refusal::Refusal as TriggerRefusal;
use base::text;
use engine::cause::Cause;
use engine::command::{Changing, Declare, End, FactAsk, Starting};
use engine::declaration::end::Ending;
use engine::declaration::fact::{FactDeclaration, FactDeclarationRow, FactEndRow};
use engine::declaration::measure::MeasureEndRow;
use engine::declaration::refusal::Refusal as DeclarationRefusal;
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use node::Header as NodeHeader;
use node::VersionRow as NodeVersionRow;
use node::link::Beginning;
use node::refusal::Refusal as NodeRefusal;
use base::id as attribute;
use record::fact::Stance;
use base::id as measure;
use record::path::Move;
use record::refusal::Refusal as RecordRefusal;
use store::action::Column as ActionColumn;
use store::declaration::end::Ends;
use store::declaration::fact::FactDeclarationColumn;
use store::node::{Column as NodeColumn, VersionColumn as NodeVersionColumn};
use store::stored::{Cell, Stored};
use transaction::refusal::Refusal as TransactionRefusal;

/// Take the row of `cells` out of the table of `S` as a superuser: as it is, or, when a reference of the database refuses it,
/// once every key, reference and check is dropped.
async fn taken_out<S: Stored>(url: &str, cells: &[Cell]) -> Result<(), String> {
    let attacker = Attacker::connect(url).await?;
    if attacker.remove::<S>(cells).await? == Landed::Accepted {
        return Ok(());
    }
    let _dropped = attacker.drop_every_constraint().await?;
    match attacker.remove::<S>(cells).await? {
        Landed::Accepted => Ok(()),
        Landed::Refused(why) => Err(format!("the row could not be taken out with every constraint dropped: {why}")),
    }
}

/// After the row was taken out the command must still be refused with exactly `cause`; anything else is what got through.
fn still_refused(got: Result<Outcome, Refusal>, cause: Cause, what: &str) -> Result<(), String> {
    match got {
        Ok(Outcome::Refused(done)) if done.cause() == cause => Ok(()),
        Ok(Outcome::Repeated(done)) if done.cause() == cause => Ok(()),
        other => Err(format!("FAULT: {what}: want {cause:?} ({}), got {other:?}", cause.code())),
    }
}

/// A text fact of `attribute`.
fn said(attribute: Uuid, value: &str) -> Result<FactAsk, String> {
    Ok(FactAsk::new(attribute, FactValue::text(text::parse(value).map_err(shown)?).map_err(shown)?, Stance::Assert))
}

/// A unit of the world, started.
async fn unit(world: &World, writer: &engine::writer::Writer) -> Result<Starting, String> {
    let starting = world.valued_starting(World::sides(true, true))?;
    ok(writer.apply(world.starts(&starting)?).await, "a unit started")?;
    Ok(starting)
}

#[test]
fn enforced_a_fact_declarations_end_taken_out_around_the_engine_does_not_bring_the_attribute_back() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let held = unit(&world, &writer).await?;
        let nick = attribute::issue();
        let declaration = FactDeclaration::parse(&nick.to_string(), &World::any_text()).map_err(shown)?;
        let declared = applied(writer.apply(world.declaring("declares a nick")?.declaring(Declare::Fact(declaration))).await, "the nick declared")?;
        let ending = Ending::parse(&declared.transaction().to_string(), 1).map_err(shown)?;
        ok(writer.apply(world.declaring("ends the nick")?.ending(End::Fact(ending))).await, "the nick ended")?;
        let states = |ask: FactAsk| world.command("states a fact", Vec::new()).map(|command| command.changing(Changing::new(held.unit()).stating(ask)));
        ok(writer.apply(states(world.fact("another name")?)?).await, "the good case: a fact of a standing attribute")?;
        let cause = Cause::Declaration(DeclarationRefusal::AttributeNotDeclared);
        denied(writer.apply(states(said(nick, "a nick")?)?).await, cause.clone(), "the good case: a fact of the ended attribute")?;
        let ends: Vec<FactEndRow<Read>> = rows(&lane.walls, &writer, Ends::Fact).await?;
        let end = ends.first().ok_or_else(|| String::from("the wall holds no end"))?;
        taken_out::<FactEndRow>(&lane.url, &end.cells().map_err(shown)?).await?;
        still_refused(writer.apply(states(said(nick, "a nick")?)?).await, cause, "a fact of an attribute whose end was taken out around the engine")
    })
}

#[test]
fn enforced_a_measures_end_taken_out_around_the_engine_does_not_let_value_move_in_the_ended_measure() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let held = unit(&world, &writer).await?;
        let spare = measure::issue();
        let declared = applied(
            writer.apply(world.declaring("declares a spare measure")?.declaring(Declare::Measure(measure::parse(&spare.to_string()).map_err(shown)?))).await,
            "the spare measure declared",
        )?;
        let ending = Ending::parse(&declared.transaction().to_string(), 1).map_err(shown)?;
        ok(writer.apply(world.declaring("ends the spare measure")?.ending(End::Measure(ending))).await, "the spare measure ended")?;
        ok(writer.apply(world.change(held.unit(), 5)?).await, "the good case: value moves in a standing measure")?;
        let owes = |amount: i64| -> Result<engine::command::Command, String> {
            let path = Move::declared(spare, World::amount(amount)?, held.unit(), world.treasury()?).map_err(shown)?;
            world.command("moves value in the spare measure", vec![path])
        };
        let cause = Cause::Declaration(DeclarationRefusal::MeasureNotDeclared);
        denied(writer.apply(owes(1)?).await, cause.clone(), "the good case: value in the ended measure")?;
        let ends: Vec<MeasureEndRow<Read>> = rows(&lane.walls, &writer, Ends::Measure).await?;
        let end = ends.first().ok_or_else(|| String::from("the wall holds no measure end"))?;
        taken_out::<MeasureEndRow>(&lane.url, &end.cells().map_err(shown)?).await?;
        still_refused(writer.apply(owes(1)?).await, cause, "value moved in a measure whose end was taken out around the engine")
    })
}

#[test]
fn enforced_a_required_facts_declaration_taken_out_around_the_engine_does_not_let_a_start_go_without_it() -> Result<(), String> {
    run(async {
        let code = attribute::issue();
        let mut world = World::mounting().with_nodes().describes(vec![(code, World::any_text().needing(base::fact::Need::Required))]);
        let (lane, writer) = one(&mut world).await?;
        let with_code = world.valued_starting(World::sides(true, true))?.stating(said(code, "a code")?);
        ok(writer.apply(world.starts(&with_code)?).await, "the good case: a start stating the required code")?;
        let cause = Cause::of_record(RecordRefusal::StartWithoutFact);
        denied(writer.apply(world.starts(&world.valued_starting(World::sides(true, true))?)?).await, cause.clone(), "the good case: a start without the required code")?;
        let declared: Vec<FactDeclarationRow<Read>> = rows(&lane.walls, &writer, FactDeclarationColumn::Table).await?;
        let row = declared.iter().find(|row| row.declaration().attribute() == code).ok_or_else(|| String::from("no declaration of the code"))?;
        taken_out::<FactDeclarationRow>(&lane.url, &row.cells().map_err(shown)?).await?;
        still_refused(
            writer.apply(world.starts(&world.valued_starting(World::sides(true, true))?)?).await,
            cause,
            "a start without a required fact whose declaration was taken out around the engine",
        )
    })
}

#[test]
fn enforced_an_act_nodes_action_row_taken_out_around_the_engine_does_not_open_the_act_node_to_a_join() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let member = unit(&world, &writer).await?;
        let starting = world.valued_starting(World::sides(true, true))?;
        let done = applied(writer.apply(world.starts(&starting)?).await, "an act that starts a unit")?;
        let acts: Vec<ActionRow<Read>> = rows(&lane.walls, &writer, ActionColumn::Table).await?;
        let act = acts.iter().find(|row| row.transaction() == done.transaction()).ok_or_else(|| String::from("the act has no action row"))?;
        let nodes: Vec<NodeHeader<Read>> = rows(&lane.walls, &writer, NodeColumn::Table).await?;
        let act_node = nodes.into_iter().find(|header| header.id() == act.node()).ok_or_else(|| String::from("the act's node has no node row"))?;
        let begins = world.command("a structural node", Vec::new())?;
        let begun = Beginning::by(world.wall, begins.transaction(), 0, &starting, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        ok(writer.apply(begins.beginning(begun)).await, "the good case: a structural node begun")?;
        let joins = || world.command("joins the act's node", Vec::new()).map(|command| command.joining(&member, &act_node));
        let cause = Cause::of_node(NodeRefusal::ActNodeTakesNoRequest);
        denied(writer.apply(joins()?).await, cause.clone(), "the good case: a join at an act's node")?;
        taken_out::<ActionRow>(&lane.url, &act.cells().map_err(shown)?).await?;
        still_refused(writer.apply(joins()?).await, cause, "a join at an act's node whose action row was taken out around the engine")
    })
}

#[test]
fn enforced_a_nodes_last_version_taken_out_around_the_engine_does_not_let_a_restatement_through() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes().stating_on_nodes();
        let (lane, writer) = one(&mut world).await?;
        let first = unit(&world, &writer).await?;
        let begins = world.command("a structural node", Vec::new())?;
        let node = Beginning::by(world.wall, begins.transaction(), 0, &first, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        ok(writer.apply(begins.beginning(node.clone())).await, "a node begun")?;
        let states = |value: &str| -> Result<engine::command::Command, String> { Ok(world.command("states a node's fact", Vec::new())?.changing(Changing::node(node.id()).stating(world.fact(value)?))) };
        ok(writer.apply(states("a ward")?).await, "the good case: the node states a ward")?;
        let cause = Cause::Transaction(TransactionRefusal::ChangesNothing);
        denied(writer.apply(states("a ward")?).await, cause.clone(), "the good case: the ward the node holds, again")?;
        let versions: Vec<NodeVersionRow<Read>> = rows(&lane.walls, &writer, NodeVersionColumn::Table).await?;
        let last = versions.iter().filter(|row| row.node() == node.id()).max_by_key(|row| row.version()).ok_or_else(|| String::from("the node has no version"))?;
        if last.version() != 2 {
            return Err(format!("the node's last version is {}, want 2", last.version()));
        }
        taken_out::<NodeVersionRow>(&lane.url, &last.cells().map_err(shown)?).await?;
        still_refused(writer.apply(states("a ward")?).await, cause, "a node's fact restated after its last version was taken out around the engine")
    })
}

#[test]
fn enforced_an_act_nodes_action_row_taken_out_around_the_engine_does_not_let_the_act_nodes_facts_change() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes().stating_on_nodes();
        let (lane, writer) = one(&mut world).await?;
        let starting = world.valued_starting(World::sides(true, true))?;
        let done = applied(writer.apply(world.starts(&starting)?).await, "an act that starts a unit")?;
        let acts: Vec<ActionRow<Read>> = rows(&lane.walls, &writer, ActionColumn::Table).await?;
        let act = acts.iter().find(|row| row.transaction() == done.transaction()).ok_or_else(|| String::from("the act has no action row"))?;
        let begins = world.command("a structural node", Vec::new())?;
        let node = Beginning::by(world.wall, begins.transaction(), 0, &starting, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
        ok(writer.apply(begins.beginning(node.clone())).await, "a structural node begun")?;
        let states = |id: Uuid| -> Result<engine::command::Command, String> { Ok(world.command("states a node's fact", Vec::new())?.changing(Changing::node(id).stating(world.fact("a ward")?))) };
        ok(writer.apply(states(node.id())?).await, "the good case: a structural node states a fact")?;
        let cause = Cause::of_node(NodeRefusal::ActNodeTakesNoRequest);
        denied(writer.apply(states(act.node())?).await, cause.clone(), "the good case: an act's node states a fact")?;
        taken_out::<ActionRow>(&lane.url, &act.cells().map_err(shown)?).await?;
        still_refused(writer.apply(states(act.node())?).await, cause, "an act's node stated a fact after its action row was taken out around the engine")
    })
}

/// An origin key of the world's origin and agent, of the id and secret given.
fn key_of(world: &World, key: Uuid, secret: &[u8]) -> Result<OriginKey, String> {
    OriginKey::new(|named| match named { KeyNamed::Origin => world.origin, KeyNamed::Id => key, KeyNamed::Agent => world.agent }, secret).map_err(shown)
}

/// A command that starts a unit, signed by `key`.
fn signed_by(world: &World, key: OriginKey) -> Result<engine::command::Command, String> {
    Ok(engine::command::Command::new(world.received_with(key)?, String::from("starts a unit under a chosen key"), Vec::new()).map_err(shown)?.starting(world.valued_starting(World::sides(true, true))?))
}

#[test]
fn enforced_an_origin_keys_end_taken_out_around_the_engine_does_not_let_the_ended_key_prove_after_the_next_key_act() -> Result<(), String> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let secret: Vec<u8> = id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect();
        let (second, third) = (id::issue(), id::issue());
        ok(writer.apply(world.command("begins a key", Vec::new())?.beginning_key(key_of(&world, second, &secret)?.public())).await, "the second key begun")?;
        ok(writer.apply(signed_by(&world, key_of(&world, second, &secret)?)?).await, "the good case: the second key proves a command while it stands")?;
        ok(writer.apply(world.command("ends a key", Vec::new())?.ending_key(second)).await, "the second key ended")?;
        match writer.apply(signed_by(&world, key_of(&world, second, &secret)?)?).await {
            Ok(Outcome::Unproven(TriggerRefusal::KeyEnded)) => {}
            other => return Err(format!("the good case, an ended key: want Unproven(KeyEnded), got {other:?}")),
        }
        let ends: Vec<KeyEndRow<Read>> = rows(&lane.walls, &writer, EndColumn::Table).await?;
        let end = ends.iter().find(|row| row.key() == second).ok_or_else(|| String::from("the second key has no end row"))?;
        taken_out::<KeyEndRow>(&lane.url, &end.cells().map_err(shown)?).await?;
        ok(writer.apply(world.command("begins a third key", Vec::new())?.beginning_key(key_of(&world, third, &secret)?.public())).await, "a later act of the origin's keys")?;
        match writer.apply(signed_by(&world, key_of(&world, second, &secret)?)?).await {
            Ok(Outcome::Unproven(TriggerRefusal::KeyEnded)) => Ok(()),
            other => Err(format!("FAULT: a key whose end row was taken out around the engine: want Unproven(KeyEnded), got {other:?}")),
        }
    })
}
