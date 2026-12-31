//! Reads the wall's memory from the database.

use super::census::Census;
use super::staged::Staging;
use super::whole::Memory;
use crate::origins::OriginRows;
use crate::refusal::Refusal;
use crate::sealing::held::HeldUnit;
use crate::store::{Prepared, Work};
use base::id::Uuid;
use base::mark::Read;
use node::change::Change;
use node::member::Member;
use node::roster::Roster;
use record::fact::FactRow;
use record::start::Start;
use record::state::VersionRow;
use record::value::HoldingRow;
use sea_query::{Expr, ExprTrait, IntoIden, Query};
use std::collections::{BTreeMap, BTreeSet};
use store::action::Column as ActionColumn;
use store::declaration::fact::Lined;
use store::grant::Column as GrantColumn;
use store::node::change::Column as MembershipColumn;
use store::record::fact::FactColumn;
use store::record::start::StartColumn;
use store::record::state::VersionColumn;
use store::record::value::HoldingColumn;
use store::stored::{Cell, Stored};
use store::wall;

impl Memory {
    /// The wall's memory, read from the database inside `work`: the last row of each membership and each grant node, the
    /// starts, each unit's last version and last fact of each attribute, and each holding made again from the paths
    /// (`Work::rebuilt_holdings`): no holding row is read, so a holding row taken out, put back or changed is never a balance
    /// the writer decides from. A unit `held` holds out gets no holding: no command that touches it is decided. An act of
    /// `failing`, whose rows fail their tag or the seal, is left out of the agents' last refusals.
    ///
    /// # Errors
    /// The database's refusal, or the units' refusal of a stored row.
    pub(crate) async fn load(work: &mut Work, held: &BTreeMap<Uuid, HeldUnit>, failing: &BTreeSet<Uuid>) -> Result<Self, Refusal> {
        let wall = work.wall();
        let memberships = Prepared::select(&Query::select().columns(Change::<Read>::columns()).from(MembershipColumn::Table).and_where(wall::holds(wall, MembershipColumn::Wall)).to_owned())?;
        let grants = Prepared::select(&Query::select().columns(crate::grant::Row::<Read>::columns()).from(GrantColumn::Table).and_where(wall::holds(wall, GrantColumn::Wall)).to_owned())?;
        let versions = Prepared::select(&Query::select().columns(VersionRow::<Read>::columns()).from(VersionColumn::Table).and_where(wall::holds(wall, VersionColumn::Wall)).to_owned())?;
        let starts = Prepared::select(&Query::select().columns(Start::<Read>::columns()).from(StartColumn::Table).and_where(wall::holds(wall, StartColumn::Wall)).to_owned())?;
        let in_facts = Expr::col((FactColumn::Table, FactColumn::Wall)).eq(Expr::val(Cell::Id(wall).value()));
        let facts = Prepared::select(&Lined::Facts.current(wall, FactRow::<Read>::columns().into_iter().map(IntoIden::into_iden), in_facts))?;
        let rows: Vec<Change<Read>> = work.select(memberships).await?;
        let held_grants: Vec<crate::grant::Row<Read>> = work.select(grants).await?;
        let made: Vec<VersionRow<Read>> = work.select(versions).await?;
        // Every fact and holding row of the wall, each a change of the version of its unit and transaction: a version read
        // back is the last version a new one follows only once its chain, from version 1, is made again from them.
        let every_fact = Prepared::select(&Query::select().columns(FactRow::<Read>::columns()).from(FactColumn::Table).and_where(wall::holds(wall, FactColumn::Wall)).to_owned())?;
        let every_holding =
            Prepared::select(&Query::select().columns(HoldingRow::<Read>::columns()).from(HoldingColumn::Table).and_where(wall::holds(wall, HoldingColumn::Wall)).to_owned())?;
        let changed_facts: Vec<FactRow<Read>> = work.select(every_fact).await?;
        let changed_holdings: Vec<HoldingRow<Read>> = work.select(every_holding).await?;
        let mut measured: BTreeMap<Uuid, HoldingRow<Read>> = BTreeMap::new();
        for row in &changed_holdings {
            let _first = measured.entry(row.measure()).or_insert_with(|| row.clone());
        }
        let begun: Vec<Start<Read>> = work.select(starts).await?;
        let stated: Vec<FactRow<Read>> = work.select(facts).await?;
        let standing: Vec<&Start<Read>> = begun.iter().filter(|start| !held.contains_key(&start.unit())).collect();
        let holdings = work.rebuilt_holdings(&standing).await?;
        // The wall's root is over each unit's last version as stored; the versions memory decides from are the chains held below.
        let wall_root = Self::rooted(&Self::latest(made.clone()))?;
        let unders: BTreeMap<Uuid, record::start::Under> = begun.iter().map(|start| (start.unit(), start.under().clone())).collect();
        let mut atoms: BTreeSet<Member> = BTreeSet::new();
        let acts = Self::refusing(work, failing, &mut atoms).await?;
        let actions = Prepared::select(&Query::select().columns(<action::Row>::columns()).from(ActionColumn::Table).and_where(wall::holds(wall, ActionColumn::Wall)).to_owned())?;
        let actions: Vec<action::Row<Read>> = work.select(actions).await?;
        atoms.extend(actions.iter().map(|row| Member::Action(row.id())));
        let act_nodes: BTreeSet<Uuid> = actions.iter().map(action::Row::node).collect();
        let (node_headers, node_rows) = Self::nodes_of(work).await?;
        let used = Self::used_of(work, &acts, &actions, &made, failing).await?;
        let owners = Self::owned(&acts.by_tx, &begun, &node_rows, failing)?;
        let refusals = acts.refusals;
        let agents = acts.by_tx;
        let OriginRows { begun: key_rows, ended: key_ends } = work.origin_rows().await?;
        let declared = work.declared().await?;
        let kinds = Self::kinds_of(work, &acts.applied, &actions).await?;
        let mut memory = Self {
            wall,
            roster: Roster::from_latest(wall, &rows)?,
            census: Census::none(),
            grants: held_grants.into_iter().map(|row| (row.node(), row)).collect(),
            wall_root,
            starts: BTreeMap::new(),
            versions: Self::chains(made, changed_facts, changed_holdings, &unders),
            facts: BTreeMap::new(),
            stating: BTreeMap::new(),
            kind_units: BTreeMap::new(),
            kind_nodes: BTreeMap::new(),
            unique: BTreeMap::new(),
            holdings,
            refusals,
            used,
            staged: Staging::Nothing,
            key_rows,
            key_ends,
            declared,
            measured,
            node_headers: BTreeMap::new(),
            node_rows,
            act_nodes,
            atoms,
            owners,
            agents,
            kinds,
            built_in: Self::built_in_of(wall)?,
        };
        for start in begun {
            memory.keep_start(start);
        }
        for row in stated {
            memory.keep_fact(row);
        }
        for header in node_headers.into_values() {
            memory.keep_header(header);
        }
        memory.count_again()?;
        Ok(memory)
    }
}
