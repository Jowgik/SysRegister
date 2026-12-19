//! The reading of the units a unit is linked to.

use super::unit_bodies::LinkedUnitAnswer;
use crate::Front;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::read::Read;
use record::start::Start;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use store::stored::Cell;

impl Front {
    /// The units `unit`, a unit of the kind `kind`, is linked to by the links its kind declares (founder-rulings.md#place, 2026-12-01:
    /// "get returns the linked units by name"). The node is the only record of a link: a link of the kind is a node of its node kind that
    /// the unit is the first member of, and whose other current member is a unit of its target kind. A kind declares no two links of one
    /// target and one node kind (`link_def`), so the node names its field. A linked unit the agent's read grant does not reach is not
    /// listed. Each link's units are in the order of the nodes' ids.
    ///
    /// # Errors
    /// The refusals of the reads.
    pub(super) async fn linked_units(&self, opened: &crate::Opened, reader: &crate::grant::Reader, unit: Uuid, kind: &str) -> Result<Vec<LinkedUnitAnswer>, Refusal> {
        let kinds = self.carriages(opened).await?.in_force(opened.writer.wall())?;
        let declared = kinds.links_of(kind).map_err(|_unheld| Refusal::KindUnknown)?;
        if declared.is_empty() {
            return Ok(Vec::new());
        }
        let walls = self.walls(&opened.environment);
        let own = Read::<node::change::Change<Marked>>::of()?.equals(store::node::change::Column::Reference(node::member::Atom::Record), Cell::Id(unit));
        let mine: Vec<node::change::Change<Marked>> = walls.select(&opened.writer, &own).await?;
        let nodes: Vec<Uuid> = mine.iter().map(node::change::Change::node).collect::<BTreeSet<Uuid>>().into_iter().collect();
        if nodes.is_empty() {
            return Ok(Vec::new());
        }
        let headed = Read::<node::Header<Marked>>::of()?.among(store::node::Column::Id, nodes.iter().map(|each| Cell::Id(*each)).collect());
        let headers: Vec<node::Header<Marked>> = walls.select(&opened.writer, &headed).await?;
        let all = Read::<node::change::Change<Marked>>::of()?.among(store::node::change::Column::Node, nodes.iter().map(|each| Cell::Id(*each)).collect());
        let changes: Vec<node::change::Change<Marked>> = walls.select(&opened.writer, &all).await?;
        // The current members of each node: a member is current when its last change joins it.
        let mut latest: BTreeMap<(Uuid, Uuid), &node::change::Change<Marked>> = BTreeMap::new();
        for change in &changes {
            if let node::member::Member::Record(member) = change.member() {
                match latest.entry((change.node(), member)) {
                    Entry::Vacant(vacant) => {
                        let _first = vacant.insert(change);
                    }
                    Entry::Occupied(mut held) => {
                        if change.sequence() > held.get().sequence() {
                            let _earlier = held.insert(change);
                        }
                    }
                }
            }
        }
        let mut members: BTreeMap<Uuid, Vec<(i64, Uuid)>> = BTreeMap::new();
        for ((holder, member), change) in &latest {
            if change.step() == node::change::Step::Join {
                match members.entry(*holder) {
                    std::collections::btree_map::Entry::Occupied(mut held) => held.get_mut().push((change.place(), *member)),
                    std::collections::btree_map::Entry::Vacant(first) => {
                        let _first = first.insert(vec![(change.place(), *member)]);
                    }
                }
            }
        }
        let others: Vec<Uuid> = members.values().flatten().map(|(_place, member)| *member).collect();
        let started = Read::<Start<Marked>>::of()?.among(store::record::start::StartColumn::Unit, others.iter().map(|each| Cell::Id(*each)).collect());
        let starts: Vec<Start<Marked>> = walls.select(&opened.writer, &started).await?;
        let kind_of: BTreeMap<Uuid, &str> = starts.iter().map(|start| (start.unit(), start.under().name())).collect();
        let reached = reader.scope(others).await?;
        let mut answers = Vec::new();
        for (field, link) in declared.each() {
            for header in headers.iter().filter(|header| header.under().name() == link.through()) {
                if let Some(joined) = members.get(&header.id())
                    && joined.iter().min().map(|(_place, first)| *first) == Some(unit)
                {
                    for (_place, other) in joined.iter().filter(|(_place, member)| *member != unit) {
                        if kind_of.get(other) == Some(&link.target()) && reached.reaches(*other) {
                            answers.push(LinkedUnitAnswer { field: String::from(field), unit: other.to_string(), node: header.id().to_string() });
                        }
                    }
                }
            }
        }
        Ok(answers)
    }
}
