//! The properties every unit requires (founder-rulings.md#atoms-and-units, 2026-11-12: "we have some required properties for
//! an unit. id, time, hash, seal. no?", then "state and facts are also required."). A unit realized from each of the five
//! atoms is written through the engine, and its row is read back: its id, the writer's time and its leaf (the hash). Its seal
//! is an entry of the block of its commit naming the atom's table. Its state and its facts are each a table of the schema that
//! holds them for that atom: which table holds what is the exhaustive match `holder` over the schema's steps, so a step added
//! to the schema does not compile here until it is named. A property no table holds is a gap of the atom, and the check fails
//! naming it (ban 7: kept failing, never weakened). State is a versioned row of the unit at a time, as the record's versions
//! are (founder-rulings.md#state).

use crate::common::{Failure, World, acts, applied, one, rows, run};
use engine::writer::Writer;
use seal::publish::Publication;
use action::Row as ActionRow;
use store::action::Column as ActionColumn;
use engine::outcome::Applied;
use engine::schema::Step;
use engine::sealing::{BlockColumn, BlockRow};
use engine::walls::Walls;
use node::VersionRow as NodeVersionRow;
use store::node::VersionColumn as NodeVersionColumn;
use record::state::VersionRow;
use store::record::state::VersionColumn;
use seal::table::Table as SealTable;
use store::transaction::Column as TransactionColumn;
use base::id::Uuid;
use transaction::Header;



/// The five atoms (founder-rulings.md#atoms-and-units: "atoms - records, action, transaction, trigger and node").
#[derive(Debug, Clone, PartialEq, Eq)]
enum Atom {
    Record,
    Trigger,
    Action,
    Transaction,
    Node,
}

/// What a table of the schema holds for its atom: the unit's own row (its id, time and leaf), its state or its facts.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Holds {
    Row,
    State,
    Facts,
}

/// Which atom each step's table belongs to and what it holds for it. The seal's own tables and the declarations belong to no
/// atom: a declaration is no unit (founder-rulings.md#fact-and-unit). The paths and the membership changes are the
/// transaction's own rows (founder-rulings.md#transaction, rule 1; design.md section 3).
const fn holder(step: &Step) -> Option<(Atom, Holds)> {
    match step {
        Step::Units | Step::UnitLookup => Some((Atom::Record, Holds::Row)),
        Step::Versions | Step::Holdings | Step::HoldingLookup => Some((Atom::Record, Holds::State)),
        Step::Facts | Step::FactLookup => Some((Atom::Record, Holds::Facts)),
        Step::Triggers | Step::TriggerTimes | Step::TriggerKeysShared | Step::TriggerAsks | Step::TriggerTransactions => Some((Atom::Trigger, Holds::Row)),
        Step::Transactions | Step::Paths => Some((Atom::Transaction, Holds::Row)),
        Step::TransactionFacts => Some((Atom::Transaction, Holds::Facts)),
        Step::Actions | Step::ActionTransactions | Step::ActionLookup => Some((Atom::Action, Holds::Row)),
        Step::ActionFacts => Some((Atom::Action, Holds::Facts)),
        Step::TriggerFacts => Some((Atom::Trigger, Holds::Facts)),
        // A node's state is its memberships and its versions (founder-rulings.md#atoms-and-units, "agreed with the
        // recommendation."): the membership changes and the references that hold them to the atoms' tables.
        Step::Memberships | Step::MembershipReferences | Step::NodeVersions | Step::NodeCurrent | Step::NodeVersionLookup | Step::NodeCurrentLookup => {
            Some((Atom::Node, Holds::State))
        }
        Step::Nodes | Step::ActNodes | Step::GrantNodes => Some((Atom::Node, Holds::Row)),
        Step::NodeFacts | Step::NodeFactLookup => Some((Atom::Node, Holds::Facts)),
        Step::Blocks | Step::FactDeclarations | Step::FactDeclarationEnds | Step::Measures | Step::MeasureEnds | Step::OriginKeys | Step::OriginKeyEnds | Step::WallRootNodes | Step::Commands | Step::Repeats | Step::RepeatBlocks | Step::VerdictColumn
        | Step::OriginKeyLookup | Step::OriginKeyEndLookup | Step::OriginKeyMeta | Step::OriginKeyMetaTable | Step::Attempts
        | Step::RowSecurity | Step::FoundedWalls | Step::RequestLog | Step::RefusalUnits | Step::RefusalSeals => None,
    }
}

/// Whether the atom is written once, so that its one version and its leaf are its state (founder-rulings.md#atoms-and-units,
/// "agreed with the recommendation."): the record and the node are versioned and hold their state in tables of their own.
const fn written_once(atom: &Atom) -> bool {
    match atom {
        Atom::Trigger | Atom::Action | Atom::Transaction => true,
        Atom::Record | Atom::Node => false,
    }
}

/// Which atom a sealed table belongs to; none for a table outside the seal (the attempts, the wall's root paths).
const fn sealed(table: &SealTable) -> Option<Atom> {
    match table {
        SealTable::ActionFacts | SealTable::Actions => Some(Atom::Action),
        SealTable::Commands | SealTable::Memberships | SealTable::Repeats | SealTable::TransactionFacts | SealTable::Transactions | SealTable::Paths => Some(Atom::Transaction),
        SealTable::ActNodes | SealTable::GrantNodes | SealTable::NodeCurrent | SealTable::NodeFacts | SealTable::NodeVersions | SealTable::Nodes => Some(Atom::Node),
        SealTable::OriginKeyEnds | SealTable::OriginKeys | SealTable::TriggerFacts | SealTable::Triggers => Some(Atom::Trigger),
        SealTable::FactDeclarationEnds
        | SealTable::FactDeclarations
        | SealTable::MeasureEnds
        | SealTable::Measures
        | SealTable::UnitVersions
        | SealTable::Units
        | SealTable::Facts
        | SealTable::Holdings => Some(Atom::Record),
        SealTable::Attempts | SealTable::WallRootNodes => None,
    }
}

/// The id, time and leaf of the one unit of `atom` the commit `done` wrote, read back as the atom's own type.
async fn realized(walls: &Walls, by: &Writer, atom: Atom, done: &Applied) -> Result<(Uuid, i64, [u8; 32]), Failure> {
    let tx = done.transaction();
    let headers: Vec<Header<engine::cause::Cause, base::mark::Read>> = rows(walls, by, TransactionColumn::Table).await?;
    let header = headers.into_iter().find(|header| header.id() == tx).ok_or_else(|| Failure::missing("header of the commit's transaction", &tx))?;
    let act_nodes: Vec<action::node::Row<engine::cause::Cause, base::mark::Read>> = rows(walls, by, store::action::node::Column::Table).await?;
    let ours: Vec<&action::node::Row<engine::cause::Cause, base::mark::Read>> = act_nodes.iter().filter(|row| row.transaction() == tx).collect();
    match atom {
        Atom::Record => {
            let versions: Vec<VersionRow<base::mark::Read>> = rows(walls, by, VersionColumn::Table).await?;
            let version = versions.into_iter().find(|row| row.tx() == tx).ok_or_else(|| Failure::missing("version the start wrote", &tx))?;
            Ok((version.unit(), version.time(), version.leaf()))
        }
        Atom::Trigger => {
            let triggers = acts(walls, by).await?.triggers;
            let trigger = triggers.into_iter().find(|row| row.id() == header.trigger()).ok_or_else(|| Failure::missing("trigger of the transaction", &header.trigger()))?;
            Ok((trigger.id(), trigger.time(), trigger.leaf()))
        }
        Atom::Transaction => Ok((header.id(), header.time(), header.leaf())),
        Atom::Action => {
            let actions: Vec<ActionRow<base::mark::Read>> = rows(walls, by, ActionColumn::Table).await?;
            let action = actions
                .into_iter()
                .find(|row| ours.iter().any(|act| act.node() == row.node()))
                .ok_or_else(|| Failure::missing("action at the commit's act node", &ours))?;
            Ok((action.id(), action.time(), action.leaf()))
        }
        Atom::Node => {
            let versions: Vec<NodeVersionRow<base::mark::Read>> = rows(walls, by, NodeVersionColumn::Table).await?;
            let version = versions
                .into_iter()
                .find(|row| row.tx() == tx && ours.iter().any(|act| act.node() == row.node()))
                .ok_or_else(|| Failure::missing("version of the commit's node that the commit wrote", &ours))?;
            Ok((version.node(), version.time(), version.leaf()))
        }
    }
}

/// The properties of `atom` its realized unit lacks; none when it holds all six.
async fn lacking(atom: Atom) -> Result<Vec<&'static str>, Failure> {
    let mut world = World::new();
    let (lane, writer) = one(&mut world).await?;
    let done = applied(writer.apply(world.start()?.0).await, "a start, which writes a unit of every atom")?;
    let mut lacks = Vec::new();
    // The id: the unit is found by the id its commit names it by, a version 7 id by its type (compile proof).
    let (_id, time, leaf) = realized(&lane.walls, &writer, atom.clone(), &done).await?;
    if time != done.time() {
        lacks.push("time");
    }
    // The hash: the leaf the row states is what its fields give, so the seal recomputes it and finds nothing.
    let report = lane.walls.verify(&writer, &Publication::Nothing).await?;
    if !report.findings().is_empty() || leaf == [0; 32] {
        lacks.push("hash");
    }
    let blocks: Vec<BlockRow<base::mark::Read>> = rows(&lane.walls, &writer, BlockColumn::Table).await?;
    let block = blocks.into_iter().find(|row| row.sealed() == engine::sealing::Sealed::Act(done.transaction())).ok_or_else(|| Failure::missing("block of the commit", &done.transaction()))?;
    if !block.entries().keys().any(|named| sealed(named) == Some(atom.clone())) {
        lacks.push("seal");
    }
    let held: Vec<Holds> = Step::each().filter_map(|step| holder(&step)).filter(|(owner, _what)| *owner == atom).map(|(_owner, what)| what).collect();
    if !held.contains(&Holds::Row) {
        lacks.push("a table of its own");
    }
    if !held.contains(&Holds::State) && !written_once(&atom) {
        lacks.push("state");
    }
    if !held.contains(&Holds::Facts) {
        lacks.push("facts");
    }
    Ok(lacks)
}

async fn holds_all(atom: Atom) -> Result<(), Failure> {
    let lacks = lacking(atom.clone()).await?;
    if lacks.is_empty() { Ok(()) } else { Err(Failure::standing("property a unit of the atom lacks", &lacks).within(&atom)) }
}

#[test]
fn correct_every_record_unit_holds_id_time_hash_seal_state_and_facts() -> Result<(), Failure> {
    run(holds_all(Atom::Record))
}

#[test]
fn correct_every_trigger_unit_holds_id_time_hash_seal_state_and_facts() -> Result<(), Failure> {
    run(holds_all(Atom::Trigger))
}

#[test]
fn correct_every_action_unit_holds_id_time_hash_seal_state_and_facts() -> Result<(), Failure> {
    run(holds_all(Atom::Action))
}

#[test]
fn correct_every_transaction_unit_holds_id_time_hash_seal_state_and_facts() -> Result<(), Failure> {
    run(holds_all(Atom::Transaction))
}

#[test]
fn correct_every_node_unit_holds_id_time_hash_seal_state_and_facts() -> Result<(), Failure> {
    run(holds_all(Atom::Node))
}
