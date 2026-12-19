//! The wall every attack on rows is made against: built by the engine's typed path only, so that every table of the record
//! holds a row, and every commit is known by its number.

use crate::common::{Attack as _, Mounting as _, Lane, SIGNING, STATED, World, applied, founded, ok, rows, shown};
use action::fact::Row as ActionFactRow;
use action::operation::Operation as Primitive;
use store::action::fact::Column as ActionFactColumn;
use store::transaction::fact::Column as TransactionFactColumn;
use transaction::fact::Row as TransactionFactRow;
use unit::operations::{Operation, Bound};
use action::Row as ActionRow;
use store::action::Column as ActionColumn;
use engine::declaration::end::Ending;
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use base::id::Uuid;
use node::fact::{Ask, Decision};
use node::link::Beginning;
use node::{Header as NodeHeader, VersionRow as NodeVersionRow};
use store::node::{Column as NodeColumn, VersionColumn as NodeVersionColumn};
use base::id as attribute;
use base::fact::{FactType, FactValue};
use base::id as measure;
use base::text;
use record::start::Start;
use store::record::start::StartColumn;
use store::transaction::Column as TransactionColumn;
use engine::command::{ActFact, Changing, Declare, End};
use engine::sealing::{BlockColumn, BlockRow};
use engine::writer::{Clock, Writer};
use seal::publish::Publication;
use std::collections::BTreeMap;
use transaction::Header;
use seal::verify::Report;

/// The Entity kind of the first of the three units: it may hold value and never owe it.
const HOLDER: &str = "holder";

/// The Entity kind of the other two: they may owe and hold value.
const OWNER: &str = "owner";

/// The Operation kind whose one call starts the three units.
const THREE: &str = "three units";

/// A wall of the founding act, the declarations and the treasury, and then: declarations (two of them ended), three units, a node of two with an approval, a transfer, a
/// refusal, a leave, a rejoin, a third member, and a node inside the node.
pub(crate) struct Scene {
    pub(crate) lane: Lane,
    pub(crate) writer: Writer,
    /// The commit each id belongs to: a transaction, its trigger, a unit, a node, an action.
    owner: BTreeMap<Uuid, i64>,
}

/// The commits of the wall, by transaction, as the blocks number them.
async fn numbered(lane: &Lane, writer: &Writer) -> Result<BTreeMap<Uuid, i64>, String> {
    let blocks: Vec<BlockRow<base::mark::Read>> = rows(&lane.walls, writer, BlockColumn::Table).await?;
    Ok(blocks
        .iter()
        .filter_map(|block| match block.sealed() {
            engine::sealing::Sealed::Act(tx) => Some((tx, block.sequence())),
            engine::sealing::Sealed::Repeat(_trigger) => None,
        })
        .collect())
}

pub(crate) async fn built() -> Result<Scene, String> {
    let mut world = World::mounting().with_nodes().approving().treasured_by(OWNER);
    let (lane, writer) = founded(&mut world, Clock::System).await?;
    world.boot(&writer).await?;
    ok(writer.apply(world.moves_to("moves to the kind of a unit that holds only", HOLDER, world.valued_kind(World::sides(false, true))?, &[]).await?).await, "the wall moves to the holder kind")?;
    ok(writer.apply(world.moves_to("moves to the kind of a unit that owes and holds", OWNER, world.valued_kind(World::sides(true, true))?, &[]).await?).await, "the wall moves to the owner kind")?;
    ok(writer.apply(world.opens_treasury()?).await, "the treasury")?;
    let spare = FactDeclaration::parse(&attribute::issue().to_string(), &World::any_text()).map_err(shown)?;
    let spare_fact = applied(writer.apply(world.declaring("declares what will end")?.declaring(Declare::Fact(spare))).await, "a fact to end")?;
    let spare_measure = measure::parse(&measure::issue().to_string()).map_err(shown)?;
    let spare_held = applied(writer.apply(world.declaring("declares a measure to end")?.declaring(Declare::Measure(spare_measure))).await, "a measure to end")?;
    let ends = world
        .declaring("ends both")?
        .ending(End::Fact(Ending::parse(&spare_fact.transaction().to_string(), 1).map_err(shown)?))
        .ending(End::Measure(Ending::parse(&spare_held.transaction().to_string(), 1).map_err(shown)?));
    ok(writer.apply(ends).await, "the two declarations ended")?;
    let number = attribute::issue();
    let numbered_limits = StatedLimits::number(1, 10);
    let counting = FactDeclaration::parse(&number.to_string(), &numbered_limits).map_err(shown)?;
    let yes_no = world.approval;
    let approving = FactDeclaration::parse(&yes_no.to_string(), &StatedLimits::yes_no(0, 1)).map_err(shown)?;
    ok(
        writer.apply(world.declaring("declares a number and a yes or no")?.declaring(Declare::Fact(counting))).await,
        "a number and a yes or no",
    )?;
    let marked = [(number, unit::records::Sensitivity::NotSensitive)];
    ok(writer.apply(world.moves_to("moves to the transaction kind of the three units", STATED, World::stated_kind(&[number])?, &[number]).await?).await, "the wall moves to the transaction kind")?;
    ok(writer.apply(world.declares_signing(&[number]).await?).await, "the wall moves to the trigger kind")?;
    let name = [(world.attribute, "name")];
    let steps = vec![Bound::start("a", HOLDER, &name).map_err(shown)?, Bound::start("b", OWNER, &name).map_err(shown)?, Bound::start("c", OWNER, &name).map_err(shown)?];
    let making = Operation::declared(&[("name", unit::operations::ParameterType::Fact(FactType::Text))], Primitive::Start, steps, &marked).map_err(shown)?;
    ok(writer.apply(world.moves_to("moves to the operation kind of the three units", THREE, making, &[number]).await?).await, "the wall moves to the operation kind")?;
    let three = world
        .command("three units, with the facts of the act", Vec::new())?
        .calling(THREE, 1, Primitive::Start, &[("name", FactValue::text(text::parse("a name").map_err(shown)?).map_err(shown)?)])
        .map_err(shown)?
        .transaction_under(STATED, 1)
        .map_err(shown)?
        .trigger_under(SIGNING, 1)
        .map_err(shown)?
        .trigger_stating(ActFact::new(number, FactValue::number(3)))
        .action_stating(ActFact::new(number, FactValue::number(4)))
        .transaction_stating(ActFact::new(number, FactValue::number(5)));
    let made = applied(writer.apply(three).await, "three units")?;
    let started: Vec<Start<base::mark::Read>> = rows(&lane.walls, &writer, StartColumn::Table).await?;
    let [a, b, c] = three_of(&started, made.transaction())?;
    pinned(&lane, &writer, made.transaction(), number).await?;
    ok(writer.apply(world.change(a.unit(), 100)?).await, "a holds 100")?;
    ok(writer.apply(world.change(c.unit(), 7)?).await, "c holds 7")?;
    let begins = world.command("a node of a and b", Vec::new())?;
    let first = Beginning::by(world.wall, begins.transaction(), 0, a, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?).with(b).stating(Ask::from(approving.approve(Decision::Approved).map_err(shown)?));
    ok(writer.apply(begins.beginning(first.clone())).await, "a node begun")?;
    ok(writer.apply(world.command("a transfer", vec![world.path(5, a.unit(), b.unit())?])?).await, "a transfer")?;
    ok(writer.apply(world.command("a sells", Vec::new())?.changing(Changing::new(a.unit()).stating(world.fact("sold")?))).await, "a fact of a unit")?;
    let overdraw = world.change(a.unit(), -1_000)?;
    let refused = writer.apply(overdraw).await.map_err(shown)?;
    if !matches!(refused, engine::outcome::Outcome::Refused(_)) {
        return Err(format!("an overdraw of a unit that may not owe was not refused: {refused:?}"));
    }
    ok(writer.apply(world.command("b leaves", Vec::new())?.leaving(b, &first)).await, "a leave")?;
    ok(writer.apply(world.command("b joins again", Vec::new())?.joining(b, &first)).await, "a rejoin")?;
    ok(writer.apply(world.command("c joins", Vec::new())?.joining(c, &first)).await, "a third member")?;
    let begins = world.command("a node of c", Vec::new())?;
    let inner = Beginning::by(world.wall, begins.transaction(), 0, c, crate::common::node_under()?).map_err(shown)?.stating(crate::common::node_open()?);
    ok(writer.apply(begins.beginning(inner.clone())).await, "an inner node")?;
    ok(writer.apply(world.command("the inner node joins the node", Vec::new())?.joining(&inner, &first)).await, "a node in a node")?;
    let owner = owners(&lane, &writer).await?;
    let scene = Scene { lane, writer, owner };
    let report = scene.verify().await?;
    if report.findings().is_empty() { Ok(scene) } else { Err(format!("the scene is not clean before an attack: {:?}", report.findings())) }
}

/// The kind of the unit `THREE` starts first and the two of the owners, as the wall's start rows name them: the holder is `a`, and the two owners, in the order of their ids, `b` and `c`.
fn three_of(started: &[Start<base::mark::Read>], act: Uuid) -> Result<[&Start<base::mark::Read>; 3], String> {
    let of_act: Vec<&Start<base::mark::Read>> = started.iter().filter(|start| start.tx() == act).collect();
    if of_act.len() != 3 {
        return Err(format!("the call of {THREE} started {} units, want 3", of_act.len()));
    }
    let holder = of_act.iter().find(|start| start.under().name() == HOLDER).copied().ok_or_else(|| String::from("the call started no unit of the holder kind"))?;
    let mut owners: Vec<&Start<base::mark::Read>> = of_act.iter().filter(|start| start.under().name() == OWNER).copied().collect();
    owners.sort_by_key(|start| start.unit());
    match owners.as_slice() {
        [b, c] => Ok([holder, b, c]),
        other => Err(format!("the call started {} units of the owner kind, want 2", other.len())),
    }
}

/// The structure of the act that starts the three units: its action is realized under the operation kind it calls and its
/// transaction under the transaction kind it names, each at version 1, and each stores its one fact of `number`, the action's 4 and the transaction's 5.
async fn pinned(lane: &Lane, writer: &Writer, act: Uuid, number: Uuid) -> Result<(), String> {
    let actions: Vec<ActionRow<base::mark::Read>> = rows(&lane.walls, writer, ActionColumn::Table).await?;
    let action = actions.iter().find(|row| row.transaction() == act).ok_or_else(|| String::from("the act of the three units has no action"))?;
    if action.under().name() != THREE || action.under().version() != 1 {
        return Err(format!("the action of the three units is realized under {:?}, want {THREE} at 1", action.under()));
    }
    let headers: Vec<Header<engine::cause::Cause, base::mark::Read>> = rows(&lane.walls, writer, TransactionColumn::Table).await?;
    let header = headers.iter().find(|header| header.id() == act).ok_or_else(|| String::from("the act of the three units has no transaction"))?;
    if header.under().name() != STATED || header.under().version() != 1 {
        return Err(format!("the transaction of the three units is realized under {:?}, want {STATED} at 1", header.under()));
    }
    let named = number.to_string();
    let action_facts: Vec<ActionFactRow<'static, base::mark::Read>> = rows(&lane.walls, writer, ActionFactColumn::Table).await?;
    let held = action_facts.iter().filter(|row| row.action() == action.id()).map(|row| format!("{row:?}")).collect::<Vec<String>>();
    if held.len() != 1 || !held.iter().all(|row| row.contains(&named)) {
        return Err(format!("the action of the three units holds {held:?}, want its one fact of the number"));
    }
    let transaction_facts: Vec<TransactionFactRow<'static, base::mark::Read>> = rows(&lane.walls, writer, TransactionFactColumn::Table).await?;
    let stated = transaction_facts.iter().filter(|row| row.transaction() == act).map(|row| format!("{row:?}")).collect::<Vec<String>>();
    if stated.len() != 1 || !stated.iter().all(|row| row.contains(&named)) {
        return Err(format!("the transaction of the three units holds {stated:?}, want its one fact of the number"));
    }
    Ok(())
}

/// The commit each transaction, trigger, unit, node and action of the wall belongs to.
async fn owners(lane: &Lane, writer: &Writer) -> Result<BTreeMap<Uuid, i64>, String> {
    let commits = numbered(lane, writer).await?;
    let mut owner = BTreeMap::new();
    let headers: Vec<Header<engine::cause::Cause, base::mark::Read>> = rows(&lane.walls, writer, TransactionColumn::Table).await?;
    for header in &headers {
        let commit = *commits.get(&header.id()).ok_or_else(|| String::from("a transaction no block seals"))?;
        let _first = owner.insert(header.id(), commit);
        let _second = owner.insert(header.trigger(), commit);
    }
    let starts: Vec<Start<base::mark::Read>> = rows(&lane.walls, writer, StartColumn::Table).await?;
    for start in &starts {
        let commit = *commits.get(&start.tx()).ok_or_else(|| String::from("a start of no sealed transaction"))?;
        let _first = owner.insert(start.unit(), commit);
    }
    let versions: Vec<NodeVersionRow<base::mark::Read>> = rows(&lane.walls, writer, NodeVersionColumn::Table).await?;
    for version in versions.iter().filter(|version| version.version() == 1) {
        let commit = *commits.get(&version.tx()).ok_or_else(|| String::from("a node of no sealed transaction"))?;
        let _first = owner.insert(version.node(), commit);
    }
    let actions: Vec<ActionRow<base::mark::Read>> = rows(&lane.walls, writer, ActionColumn::Table).await?;
    for action in &actions {
        let commit = *commits.get(&action.transaction()).ok_or_else(|| String::from("an action of no sealed transaction"))?;
        let _first = owner.insert(action.id(), commit);
    }
    let nodes: Vec<NodeHeader<base::mark::Read>> = rows(&lane.walls, writer, NodeColumn::Table).await?;
    if nodes.iter().any(|node| !owner.contains_key(&node.id())) {
        return Err(String::from("a node with no first version"));
    }
    Ok(owner)
}

impl Scene {
    /// The wall's verification against nothing published.
    pub(crate) async fn verify(&self) -> Result<Report<engine::refusal::Refusal>, String> {
        self.lane.walls.verify(&self.writer, &Publication::Nothing).await.map_err(shown)
    }

    /// The commits the ids a row names belong to: where a finding on the row is to be.
    pub(crate) fn commits_of(&self, ids: &[Uuid]) -> Vec<i64> {
        let mut found: Vec<i64> = ids.iter().filter_map(|id| self.owner.get(id).copied()).collect();
        found.sort_unstable();
        found.dedup();
        found
    }
}
