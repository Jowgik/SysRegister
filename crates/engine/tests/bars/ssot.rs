//! SSOT (bar 3): each fact has one source, its transactions. A unit's current state, the balance its last line of value
//! carries, equals what its versions rebuild, the sum of every line it ever had; and each version's leaf is what the one formula
//! gives over the version before it and what changed, so a copy of state that differs from its history is seen.

use base::id as measure;
use crate::common::{Mounting as _, World, ok, one, rows, run, shown};
use engine::command::Changing;
use record::fact::FactRow;
use store::record::fact::FactColumn;
use store::record::start::StartColumn;
use record::state::{Change, Last, VersionRow};
use store::record::state::VersionColumn;
use record::value::HoldingRow;
use store::record::value::HoldingColumn;
use std::collections::BTreeMap;
use base::id::Uuid;

#[test]
fn ssot_a_units_current_balance_is_the_sum_of_its_lines_and_each_leaf_is_what_its_history_gives() -> Result<(), String> {
    run(async {
        let other_measure = measure::issue();
        let mut world = World::mounting().also_measuring(other_measure);
        let (lane, writer) = one(&mut world).await?;
        let open = World::sides(true, true);
        // A line after the start adds only to a holding the start stated (rule 3), so a opens both measures at its start.
        let starting = world.valued_starting(open.clone())?;
        let a = starting.unit();
        ok(writer.apply(world.starts(&starting)?).await, "start a")?;
        ok(writer.apply(world.change(a, 10)?).await, "a is given 10")?;
        let b = world.began(&writer, open, 0, "start b").await?;
        for minor in [5, -3, 20, -40, 7] {
            ok(writer.apply(world.change(a, minor)?).await, "a change of a")?;
            ok(writer.apply(world.change(b, -minor)?).await, "a change of b")?;
        }
        let treasury = world.treasury()?;
        let both = world.command(
            "two measures",
            vec![record::path::Move::declared(other_measure, World::amount(4)?, treasury, a).map_err(shown)?, world.path(1, treasury, a)?],
        )?;
        ok(writer.apply(both).await, "a change with paths in two measures")?;
        let renamed = world.command("a fact", Vec::new())?.changing(Changing::new(a).stating(world.fact("renamed")?));
        ok(writer.apply(renamed).await, "a change with a fact")?;

        let units: Vec<record::start::Start<base::mark::Read>> = rows(&lane.walls, &writer, StartColumn::Table).await?;
        let versions: Vec<VersionRow<base::mark::Read>> = rows(&lane.walls, &writer, VersionColumn::Table).await?;
        let facts: Vec<FactRow<base::mark::Read>> = rows(&lane.walls, &writer, FactColumn::Table).await?;
        let holdings: Vec<HoldingRow<base::mark::Read>> = rows(&lane.walls, &writer, HoldingColumn::Table).await?;

        let number_of: BTreeMap<(Uuid, Uuid), i64> =
            versions.iter().map(|version| ((version.unit(), version.tx()), version.version())).collect();
        let mut balances: BTreeMap<(Uuid, Uuid), i64> = BTreeMap::new();
        let mut last: BTreeMap<(Uuid, Uuid), (i64, i64, i64)> = BTreeMap::new();
        for line in &holdings {
            let version = *number_of.get(&(line.unit(), line.tx())).ok_or_else(|| String::from("a line with no version of its unit"))?;
            let key = (line.unit(), line.measure());
            let sum = balances.entry(key).or_insert(0);
            *sum = sum.checked_add(line.amount()).ok_or_else(|| String::from("a sum past 64 bits"))?;
            let at = (version, line.line(), line.balance());
            let newer = last.get(&key).is_none_or(|held| (at.0, at.1) > (held.0, held.1));
            if newer {
                let _earlier = last.insert(key, at);
            }
        }
        for (key, (_version, _line, current)) in &last {
            let rebuilt = balances.get(key).ok_or_else(|| String::from("a balance with no lines"))?;
            if current != rebuilt {
                return Err(format!("the current balance {current} is not what its lines rebuild, {rebuilt}"));
            }
        }
        if last.len() != 5 {
            return Err(format!("{} balances, not 5: a, b and a's second measure, and the treasury's two", last.len()));
        }

        for unit in &units {
            let mut history: Vec<&VersionRow<base::mark::Read>> = versions.iter().filter(|version| version.unit() == unit.unit()).collect();
            history.sort_by_key(|version| version.version());
            let mut chain = Last::Never;
            for (position, stored) in history.iter().enumerate() {
                let mut own_facts: Vec<&FactRow<base::mark::Read>> = facts.iter().filter(|fact| fact.unit() == unit.unit() && fact.tx() == stored.tx()).collect();
                own_facts.sort_by_key(|fact| fact.line());
                let mut own_lines: Vec<&HoldingRow<base::mark::Read>> =
                    holdings.iter().filter(|line| line.unit() == unit.unit() && line.tx() == stored.tx()).collect();
                own_lines.sort_by_key(|line| line.line());
                let changes: Vec<Change<base::mark::Read>> = own_facts
                    .into_iter()
                    .cloned()
                    .map(Change::Fact)
                    .chain(own_lines.into_iter().cloned().map(Change::Holding))
                    .collect();
                let changes = stored.changes(changes).map_err(shown)?.under(unit.under());
                let rebuilt = stored.rebuilt(&chain, &changes).map_err(shown)?;
                if rebuilt != **stored {
                    return Err(format!("version {} of a unit is not what its history rebuilds", position.saturating_add(1)));
                }
                chain = Last::Was(stored.held(&chain, &changes).map_err(shown)?);
            }
        }
        Ok(())
    })
}

/// A wall that has written several acts, applied and refused: starts, changes of value, a fact, a declaration, and refusals of
/// a unit that was never started and of a start that was already made.
async fn wall_of_acts() -> Result<(crate::common::Lane, engine::writer::Writer), String> {
    let mut world = World::mounting();
    let (lane, writer) = one(&mut world).await?;
    let open = World::sides(true, true);
    let a = world.began(&writer, open.clone(), 10, "start a").await?;
    let b = world.began(&writer, open, 3, "start b").await?;
    ok(writer.apply(world.change(a, 4)?).await, "a change of a")?;
    ok(writer.apply(world.change(b, -2)?).await, "a change of b")?;
    let renamed = world.command("a fact", Vec::new())?.changing(Changing::new(a).stating(world.fact("renamed")?));
    ok(writer.apply(renamed).await, "a change with a fact")?;
    for _round in 0..2 {
        crate::common::denied(
            writer.apply(world.change(base::id::issue(), 1)?).await,
            engine::cause::Cause::Transaction(transaction::refusal::Refusal::PathUnitUnknown),
            "a change of a unit with no start",
        )?;
    }
    ok(writer.apply(world.change(a, 1)?).await, "a change after the refusals")?;
    Ok((lane, writer))
}

#[test]
fn ssot_every_trigger_names_the_transaction_that_names_it_and_the_reverse() -> Result<(), String> {
    run(async {
        let (lane, writer) = wall_of_acts().await?;
        let headers: Vec<transaction::Header<engine::cause::Cause, base::mark::Read>> = rows(&lane.walls, &writer, store::transaction::Column::Table).await?;
        let triggers = crate::common::triggers(&lane.walls, &writer).await?;
        if headers.len() != triggers.len() || headers.len() < 8 {
            return Err(format!("{} transactions and {} triggers, not one each of at least 8 acts", headers.len(), triggers.len()));
        }
        for trigger in &triggers {
            let named = headers.iter().find(|header| header.id() == trigger.transaction());
            match named {
                Some(header) if header.trigger() == trigger.id() => {}
                Some(header) => {
                    return Err(format!("the trigger {} names transaction {}, which names trigger {}", trigger.id(), header.id(), header.trigger()));
                }
                None => return Err(format!("the trigger {} names a transaction no row holds", trigger.id())),
            }
        }
        for header in &headers {
            let named = triggers.iter().find(|trigger| trigger.id() == header.trigger());
            match named {
                Some(trigger) if trigger.transaction() == header.id() => {}
                Some(trigger) => {
                    return Err(format!("the transaction {} names trigger {}, which names transaction {}", header.id(), trigger.id(), trigger.transaction()));
                }
                None => return Err(format!("the transaction {} names a trigger no row holds", header.id())),
            }
        }
        Ok(())
    })
}

#[test]
fn ssot_every_action_names_its_acts_transaction_and_the_act_node_names_the_same_trigger_action_and_transaction() -> Result<(), String> {
    run(async {
        let (lane, writer) = wall_of_acts().await?;
        let headers: Vec<transaction::Header<engine::cause::Cause, base::mark::Read>> = rows(&lane.walls, &writer, store::transaction::Column::Table).await?;
        let actions: Vec<action::Row<base::mark::Read>> = rows(&lane.walls, &writer, store::action::Column::Table).await?;
        let acts: Vec<action::node::Row<engine::cause::Cause, base::mark::Read>> = rows(&lane.walls, &writer, store::action::node::Column::Table).await?;
        if acts.len() != headers.len() || actions.len() != headers.len() || headers.len() < 8 {
            return Err(format!("{} act nodes, {} actions and {} transactions: not one each", acts.len(), actions.len(), headers.len()));
        }
        for act in &acts {
            let header = headers.iter().find(|header| header.id() == act.transaction()).ok_or_else(|| String::from("an act node names a transaction no row holds"))?;
            let mut own = actions.iter().filter(|action| action.node() == act.node());
            let action = own.next().ok_or_else(|| String::from("an act node has no action"))?;
            if own.next().is_some() {
                return Err(String::from("an act node has two actions"));
            }
            if action.transaction() != act.transaction() {
                return Err(format!("the action {} names transaction {}, its act node names {}", action.id(), action.transaction(), act.transaction()));
            }
            if action.trigger() != header.trigger() {
                return Err(format!("the action {} names trigger {}, its transaction names {}", action.id(), action.trigger(), header.trigger()));
            }
            let members = lane.walls.act_members(&writer, act.node()).await.map_err(shown)?;
            let want = [
                node::member::Member::Trigger(header.trigger()),
                node::member::Member::Action(action.id()),
                node::member::Member::Transaction(header.id()),
            ];
            for member in want {
                if !members.contains(&member) {
                    return Err(format!("the act node does not name {member:?}, the one its rows give"));
                }
            }
        }
        Ok(())
    })
}

#[test]
fn ssot_every_node_current_row_equals_the_last_version_of_its_node_with_its_leaf() -> Result<(), String> {
    run(async {
        let (lane, writer) = wall_of_acts().await?;
        let nodes: Vec<node::Header<base::mark::Read>> = rows(&lane.walls, &writer, store::node::Column::Table).await?;
        let versions: Vec<node::VersionRow<base::mark::Read>> = rows(&lane.walls, &writer, store::node::VersionColumn::Table).await?;
        let currents: Vec<node::Current<base::mark::Read>> = rows(&lane.walls, &writer, store::node::CurrentColumn::Table).await?;
        if nodes.len() < 8 || currents.len() != nodes.len() {
            return Err(format!("{} nodes and {} current rows: not one each of at least 8", nodes.len(), currents.len()));
        }
        for header in &nodes {
            let last = versions
                .iter()
                .filter(|version| version.node() == header.id())
                .max_by_key(|version| version.version())
                .ok_or_else(|| format!("the node {} has no version", header.id()))?;
            let mut own = currents.iter().filter(|current| current.node() == header.id());
            let current = own.next().ok_or_else(|| format!("the node {} has no current row", header.id()))?;
            if own.next().is_some() {
                return Err(format!("the node {} has two current rows", header.id()));
            }
            if current.version() != last.version() || current.leaf() != last.leaf() || !current.is_of(last) {
                return Err(format!("the current row of node {} is version {}, its last version is {}", header.id(), current.version(), last.version()));
            }
        }
        Ok(())
    })
}
