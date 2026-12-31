//! The checks the five items share, one per bar where the bars ask the same of every item: what an image of the record may do
//! between two acts (immutable), the replay on a second database with its reversed control (deterministic), the membership rows
//! that rebuild a node's members (ssot), two writers racing on one wall (concurrent) and the audit of an act (audited).

use crate::common::{Image, Lane, image, recorded, rows, trigger_of, triggers};
use crate::fixture::Scene;
use base::id::Uuid;
use engine::command::Command;
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::writer::Clock;
use node::change::{Change, Step};
use node::member::Member;
use std::collections::{BTreeMap, BTreeSet};
use support::failure::Failure;
use transaction::Header;

/// The image of the scene's wall.
pub(crate) async fn imaged(lane: &Lane, scene: &Scene) -> Result<Image, Failure> {
    image(&lane.walls, &scene.writer).await
}

pub(crate) fn tables(image: &Image) -> [(&'static str, &Vec<String>); 12] {
    [
        ("units", &image.units),
        ("versions", &image.versions),
        ("facts", &image.facts),
        ("holdings", &image.holdings),
        ("triggers", &image.triggers),
        ("headers", &image.headers),
        ("paths", &image.paths),
        ("nodes", &image.nodes),
        ("node_versions", &image.node_versions),
        ("node_facts", &image.node_facts),
        ("node_current", &image.node_current),
        ("memberships", &image.memberships),
    ]
}

/// Every row `before` holds is in `after` unchanged: the engine has no path that changes or removes a row it wrote.
pub(crate) fn kept(before: &Image, after: &Image) -> Result<(), Failure> {
    for ((name, earlier), (_same, later)) in tables(before).into_iter().zip(tables(after)) {
        if let Some(lost) = earlier.iter().find(|row| !later.contains(*row)) {
            return Err(Failure::standing("rows changed or removed, each with its table", &[(name, lost)]));
        }
    }
    Ok(())
}

/// The ids of the nodes of a kind the image holds: the node rows that state what they are realized under.
fn kind_nodes(image: &Image) -> Vec<String> {
    image
        .nodes
        .iter()
        .filter(|row| row.contains("under: Some"))
        .filter_map(|row| row.split_once(", id: ").and_then(|(_head, rest)| rest.get(..36)).map(str::to_owned))
        .collect()
}

/// The rows of the nodes of a kind and of the units, facts, holdings and paths are equal, as a refused act leaves them: it writes
/// its own act node and its refusal, and nothing of what it asked.
pub(crate) fn node_rows_equal(before: &Image, after: &Image) -> Result<(), Failure> {
    let (ids_before, ids_after) = (kind_nodes(before), kind_nodes(after));
    if ids_before != ids_after {
        return Err(Failure::unequal("the nodes of a kind after a refused act", &ids_before, &ids_after));
    }
    let own = |rows: &Vec<String>| -> Vec<String> { rows.iter().filter(|row| ids_after.iter().any(|id| row.contains(id.as_str()))).cloned().collect() };
    let whole = ["units", "facts", "holdings", "paths"];
    let by_node = ["node_versions", "node_facts", "node_current", "memberships"];
    for ((name, earlier), (_same, later)) in tables(before).into_iter().zip(tables(after)) {
        let differs = if whole.contains(&name) { earlier != later } else if by_node.contains(&name) { own(earlier) != own(later) } else { false };
        if differs {
            let added: Vec<&String> = later.iter().filter(|row| !earlier.contains(*row)).collect();
            return Err(Failure::unequal("the count of rows of a table after a refused act, and the rows it added", &(earlier.len(), "none"), &(later.len(), added)).within(name));
        }
    }
    Ok(())
}

/// The count of rows of each table of the image.
pub(crate) fn sizes(image: &Image) -> Vec<(&'static str, usize)> {
    tables(image).into_iter().map(|(name, rows)| (name, rows.len())).collect()
}

/// The pattern of outcomes: applied, or the code of the refusal.
pub(crate) fn pattern(outcomes: &[Outcome]) -> Vec<String> {
    outcomes
        .iter()
        .map(|outcome| match outcome {
            Outcome::Applied(_) => String::from("applied"),
            Outcome::Refused(done) => done.cause().code().to_owned(),
            Outcome::Repeated(done) => format!("repeated {}", done.cause().code()),
            Outcome::Unproven(_) => String::from("unproven"),
        })
        .collect()
}

/// The wall's log replayed on a second database gives every outcome and every row again; the same commands with two of them
/// swapped (`swap`) give another pattern of outcomes, so the check can see order.
pub(crate) async fn replays(lane: &Lane, scene: &Scene, swap: (usize, usize)) -> Result<(), Failure> {
    let log = scene.log.lock()?.clone();
    let first = imaged(lane, scene).await?;
    let by = recorded(&lane.walls, &scene.writer).await?;
    let mut all = vec![scene.world.founded()?];
    all.extend(log.iter().map(|(_command, outcome)| outcome.clone()));
    let second_lane = lane.sharing().await?;
    let again = second_lane.refound(&scene.world, &by, Clock::Replay(all.clone())).await?;
    let mut outcomes = Vec::new();
    for (command, _was) in &log {
        outcomes.push(again.apply(command.clone()).await?);
    }
    let second = image(&second_lane.walls, &again).await?;
    let recorded_outcomes: Vec<Outcome> = log.iter().map(|(_command, outcome)| outcome.clone()).collect();
    if outcomes != recorded_outcomes {
        return Err(Failure::unequal("the outcomes of the replay", &recorded_outcomes, &outcomes));
    }
    if first != second {
        return Err(Failure::unequal("the rows of the replay", &first, &second));
    }
    let mut swapped: Vec<Command> = log.iter().map(|(command, _was)| command.clone()).collect();
    let (one, two) = swap;
    if one >= swapped.len() || two >= swapped.len() {
        return Err(Failure::unequal("the places the control swaps, each under the length of the log", &swapped.len(), &swap));
    }
    swapped.swap(one, two);
    let third_lane = lane.sharing().await?;
    let reversed = third_lane.refound(&scene.world, &by, Clock::Replay(all)).await?;
    let mut reversed_outcomes = Vec::new();
    for command in &swapped {
        reversed_outcomes.push(reversed.apply(command.clone()).await?);
    }
    if pattern(&reversed_outcomes) == pattern(&recorded_outcomes) {
        // The control: the same pattern in another order means this check cannot see order.
        return Err(Failure::unequal("the pattern of the commands in another order", "a pattern other than the log's", &pattern(&reversed_outcomes)));
    }
    Ok(())
}

/// The members each node holds, rebuilt from the membership rows alone: the last step of each (node, member) in the order of its
/// sequence, and the node's count after its last row.
pub(crate) async fn members_rebuilt(lane: &Lane, scene: &Scene) -> Result<BTreeMap<Uuid, (BTreeSet<Uuid>, i64)>, Failure> {
    let held: Vec<Change<base::mark::Read>> = rows(&lane.walls, &scene.writer, store::node::change::Column::Table).await?;
    let mut lasts: BTreeMap<(Uuid, Uuid), (i64, Step)> = BTreeMap::new();
    for change in &held {
        let Member::Record(unit) = change.member() else { continue };
        let slot = lasts.entry((change.node(), unit)).or_insert((change.sequence(), change.step()));
        if change.sequence() >= slot.0 {
            *slot = (change.sequence(), change.step());
        }
    }
    let mut by_node: BTreeMap<Uuid, (BTreeSet<Uuid>, i64)> = BTreeMap::new();
    for ((node, unit), (_sequence, step)) in lasts {
        let entry = by_node.entry(node).or_default();
        match step {
            Step::Join => {
                let _new = entry.0.insert(unit);
            }
            Step::Leave => {}
        }
    }
    let mut latest: BTreeMap<Uuid, (i64, i64)> = BTreeMap::new();
    for change in &held {
        let slot = latest.entry(change.node()).or_insert((change.place(), change.count_after()));
        if change.place() >= slot.0 {
            *slot = (change.place(), change.count_after());
        }
    }
    for (node, entry) in &mut by_node {
        entry.1 = latest.get(node).ok_or_else(|| Failure::missing("latest membership row of a node with members", node))?.1;
    }
    Ok(by_node)
}

/// What each header of the wall says: its reason, the agent and the action its trigger names, and whether it was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Audit {
    pub(crate) reason: String,
    pub(crate) agent: Uuid,
    pub(crate) action: Uuid,
    pub(crate) refusal: Option<&'static str>,
}

/// The audit of every header of the scene's wall but the founding's, in the order of the headers' times.
pub(crate) async fn audit(lane: &Lane, writer: &engine::writer::Writer) -> Result<Vec<Audit>, Failure> {
    let headers: Vec<Header<engine::cause::Cause, base::mark::Read>> = rows(&lane.walls, writer, store::transaction::Column::Table).await?;
    let held = triggers(&lane.walls, writer).await?;
    let mut ordered: Vec<&Header<engine::cause::Cause, base::mark::Read>> = headers.iter().collect();
    ordered.sort_by_key(|header| header.time());
    let mut found = Vec::new();
    for header in ordered {
        let trigger = trigger_of(&lane.walls, writer, header.id()).await?;
        let named = held.iter().find(|each| each.id() == trigger).ok_or_else(|| Failure::missing("trigger the header names", &trigger))?;
        let refusal = match header.outcome() {
            transaction::outcome::Outcome::Applied => None,
            transaction::outcome::Outcome::Refused(cause) => Some(cause.code()),
        };
        found.push(Audit { reason: header.reason().to_owned(), agent: named.agent(), action: named.action(), refusal });
    }
    Ok(found)
}

/// Two commands sent at one writer behind one barrier: each outcome.
pub(crate) async fn together(writer: &engine::writer::Writer, one: Command, two: Command) -> Result<(Result<Outcome, Refusal>, Result<Outcome, Refusal>), Failure> {
    let barrier = std::sync::Arc::new(tokio::sync::Barrier::new(2));
    let spawn = |command: Command| {
        let (writer, barrier) = (writer.clone(), std::sync::Arc::clone(&barrier));
        tokio::spawn(async move {
            let _wait = barrier.wait().await;
            writer.apply(command).await
        })
    };
    let (first, second) = (spawn(one), spawn(two));
    Ok((first.await?, second.await?))
}

/// Exactly one of two outcomes is applied and the other is refused with `code` (recorded in full or as a repeat).
pub(crate) fn one_wins(got: &(Result<Outcome, Refusal>, Result<Outcome, Refusal>), code: &str) -> Result<(), Failure> {
    let kinds: Vec<Option<String>> = [&got.0, &got.1]
        .into_iter()
        .map(|each| match each {
            Ok(Outcome::Applied(_)) => Some(String::from("applied")),
            Ok(Outcome::Refused(done)) => Some(done.cause().code().to_owned()),
            Ok(Outcome::Repeated(done)) => Some(done.cause().code().to_owned()),
            Ok(Outcome::Unproven(_)) | Err(_) => None,
        })
        .collect();
    let applied = kinds.iter().filter(|kind| kind.as_deref() == Some("applied")).count();
    let refused = kinds.iter().filter(|kind| kind.as_deref() == Some(code)).count();
    if applied == 1 && refused == 1 { Ok(()) } else { Err(Failure::unequal("the outcomes of two commands sent at once: one applied, one refused with the code", &("applied", code), &kinds)) }
}

/// The kind versions the sealed acts of the scene's wall carry, read from the action facts rows.
pub(crate) async fn carried(lane: &Lane, writer: &engine::writer::Writer) -> Result<Vec<engine::kind_rules::carried::Carried>, Failure> {
    use engine::kind_rules::carried::Carried;
    use base::fact::FactValue;
    let facts: Vec<action::fact::Row<'static, base::mark::Read>> = rows(&lane.walls, writer, store::action::fact::Column::Table).await?;
    let mut by_action: BTreeMap<Uuid, BTreeMap<Uuid, FactValue>> = BTreeMap::new();
    for fact in facts.iter().filter(|fact| Carried::owns(fact.fact().attribute())) {
        let _before = by_action.entry(fact.action()).or_default().insert(fact.fact().attribute(), fact.fact().value().clone());
    }
    let standing = crate::common::standing_terms(lane, writer).await?;
    let mut found = Vec::new();
    for held in by_action.values() {
        found.push(crate::common::carried_from(held, &standing)?);
    }
    Ok(found)
}
