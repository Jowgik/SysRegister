//! The route that reads an agent's keys.

use super::bodies::{AgentGrantAnswer, AgentKeyAnswer, AgentKeysAnswer};
use crate::{Front, Opened, Reply};
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::grant::Row;
use engine::read::Read;
use node::change::Change;
use node::member::Atom;
use record::start::Start;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::collections::btree_map::Entry;
use store::node::change::Column as ChangeColumn;
use store::stored::Cell;
use store::trigger::key::{EndColumn, KeyColumn};
use trigger::claim::Received;
use trigger::key::{KeyEnd, KeyEndRow, KeyRow, KeySet};

impl Front {
    /// `GET /v1/walls/{wall}/agents/{agent}/keys`: every key that signs as `agent` and every grant it was given, from the wall's rows. The
    /// reader's read grant must reach the agent's unit; an agent it does not reach is refused as one the wall never started, so the
    /// refusal tells nothing of it. Jowgik's portal reads it of a product's wall under that wall's own standing (`Front::proven`).
    ///
    /// # Errors
    /// The refusals of `proven` and of the read's scope; `UnitUnknown` for a unit the wall does not hold or the grant does not reach.
    pub(crate) async fn agent_keys(&self, wall: Uuid, received: &Received, agent: Uuid) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let scope = self.proven(&opened, received, &action::operation::Operation::Read).await?.scope(vec![agent]).await?;
        let named = Read::<Start<Marked>>::of()?.equals(store::record::start::StartColumn::Unit, Cell::Id(agent));
        let starts: Vec<Start<Marked>> = self.walls(&opened.environment).select(&opened.writer, &named).await?;
        if starts.is_empty() || !scope.reaches(agent) {
            return Err(Refusal::UnitUnknown);
        }
        let (keys, grants) = (self.keys_of_agent(&opened, agent).await?, self.grants_of_agent(&opened, agent).await?);
        Ok(Reply::ok(json!(AgentKeysAnswer { agent: agent.to_string(), keys, grants })))
    }

    /// The keys that sign as `agent` on the wall `opened`, each with its beginning and its end.
    async fn keys_of_agent(&self, opened: &Opened, agent: Uuid) -> Result<Vec<AgentKeyAnswer>, Refusal> {
        let walls = self.walls(&opened.environment);
        let mut rows: Vec<KeyRow<Marked>> = walls.select(&opened.writer, &Read::<KeyRow<Marked>>::of()?.equals(KeyColumn::Agent, Cell::Id(agent))).await?;
        if rows.is_empty() {
            return Ok(Vec::new());
        }
        walls.with_key_metas(&opened.writer, &mut rows).await?;
        let ended = Read::<KeyEndRow<Marked>>::of()?.among(EndColumn::Key, rows.iter().map(|row| Cell::Id(row.public().id())).collect());
        let ends: Vec<KeyEndRow<Marked>> = walls.select(&opened.writer, &ended).await?;
        let held = KeySet::of(opened.writer.wall(), &rows, &ends)?;
        let mut keys = Vec::new();
        for row in &rows {
            let key = held.named(row.public().id())?;
            let meta = key.meta();
            keys.push(AgentKeyAnswer {
                key: key.id().to_string(),
                name: meta.map(|each| each.name().to_owned()),
                reason: meta.map(|each| each.reason().to_owned()),
                developer: meta.map(|each| each.ordered_by().to_string()),
                tag: meta.map(|each| each.tag().word().to_owned()),
                role: meta.map(|each| each.role().word().to_owned()),
                began: key.validity().start(),
                ended: match key.validity().end() {
                    KeyEnd::Open => None,
                    KeyEnd::Ended(at) => Some(at),
                },
            });
        }
        Ok(keys)
    }

    /// The numbers of the operations `agent` holds a grant of on the wall `opened` now, whatever each grant's scope.
    ///
    /// # Errors
    /// The refusals of the reads.
    pub(crate) async fn operations_held(&self, opened: &Opened, agent: Uuid) -> Result<BTreeSet<i64>, Refusal> {
        Ok(self.grants_of_agent(opened, agent).await?.iter().filter(|grant| grant.held).map(|grant| grant.operation).collect())
    }

    /// The grants `agent` was given on the wall `opened`: each grant node it ever joined, and whether the last row of its membership
    /// joins it.
    async fn grants_of_agent(&self, opened: &Opened, agent: Uuid) -> Result<Vec<AgentGrantAnswer>, Refusal> {
        let walls = self.walls(&opened.environment);
        let met = Read::<Change<Marked>>::of()?.equals(ChangeColumn::Reference(Atom::Record), Cell::Id(agent));
        let changes: Vec<Change<Marked>> = walls.select(&opened.writer, &met).await?;
        let mut last: BTreeMap<Uuid, &Change<Marked>> = BTreeMap::new();
        for change in &changes {
            match last.entry(change.node()) {
                Entry::Vacant(first) => {
                    let _first = first.insert(change);
                }
                Entry::Occupied(mut held) => {
                    if held.get().sequence() < change.sequence() {
                        let _earlier = held.insert(change);
                    }
                }
            }
        }
        if last.is_empty() {
            return Ok(Vec::new());
        }
        let granting = Read::<Row<Marked>>::of()?.among(store::grant::Column::Node, last.keys().map(|node| Cell::Id(*node)).collect());
        let nodes: Vec<Row<Marked>> = walls.select(&opened.writer, &granting).await?;
        Ok(nodes
            .iter()
            .filter_map(|grant| last.get(&grant.node()).map(|change| (grant, change)))
            .map(|(grant, change)| AgentGrantAnswer {
                node: grant.node().to_string(),
                operation: grant.operation().number(),
                held: change.step().joins(),
            })
            .collect())
    }
}
