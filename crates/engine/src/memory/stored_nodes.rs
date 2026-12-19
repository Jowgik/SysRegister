//! Reads the wall's nodes from the stored rows.

use super::node_rows::NodeRows;
use super::whole::Memory;
use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use base::id::Uuid;
use base::mark::Read;
use sea_query::Query;
use std::collections::BTreeMap;
use store::node::{Column as NodeColumn, FactColumn as NodeFactColumn, VersionColumn as NodeVersionColumn};
use store::stored::Stored;
use store::wall;

impl Memory {
    /// Every node of the wall, by id, and the stored versions of each with their fact rows.
    pub(super) async fn nodes_of(work: &mut Work) -> Result<(BTreeMap<Uuid, node::Header<Read>>, BTreeMap<Uuid, NodeRows>), Refusal> {
        let wall = work.wall();
        let headers = Prepared::select(&Query::select().columns(<node::Header>::columns()).from(NodeColumn::Table).and_where(wall::holds(wall, NodeColumn::Wall)).to_owned())?;
        let versions =
            Prepared::select(&Query::select().columns(<node::VersionRow>::columns()).from(NodeVersionColumn::Table).and_where(wall::holds(wall, NodeVersionColumn::Wall)).to_owned())?;
        let facts =
            Prepared::select(&Query::select().columns(<node::FactRow>::columns()).from(NodeFactColumn::Table).and_where(wall::holds(wall, NodeFactColumn::Wall)).to_owned())?;
        let headers: Vec<node::Header<Read>> = work.select(headers).await?;
        let versions: Vec<node::VersionRow<Read>> = work.select(versions).await?;
        let facts: Vec<node::FactRow<Read>> = work.select(facts).await?;
        let mut rows: BTreeMap<Uuid, NodeRows> = BTreeMap::new();
        for version in versions {
            rows.entry(version.node()).or_insert_with(NodeRows::none).versions.push(version);
        }
        for fact in facts {
            rows.entry(fact.node()).or_insert_with(NodeRows::none).add_fact(fact);
        }
        Ok((headers.into_iter().map(|header| (header.id(), header)).collect(), rows))
    }
}
