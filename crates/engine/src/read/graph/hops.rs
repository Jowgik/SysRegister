//! Each hop of a graph read, at its head.

use super::head::Head;
use super::unreached::Unreached;
use crate::grant::ReadScope;
use crate::read::as_of::AsOf;
use crate::read::chosen::Chosen;
use crate::read::last_stood::last_stood;
use crate::read::state::State;
use crate::read::table::Read;
use crate::refusal::Refusal;
use crate::store::Prepared;
use base::id::Uuid;
use base::mark::Read as Marked;
use node::change::Change;
use node::member::{Atom, Member};
use record::fact::FactRow;
use record::refusal::Refusal as RecordRefusal;
use record::start::Start;
use record::state::VersionRow;
use record::value::HoldingRow;
use sea_query::{Expr, ExprTrait, IntoIden};
use std::collections::BTreeMap;
use store::declaration::fact::Lined;
use store::node::change::Column as ChangeColumn;
use store::record::fact::FactColumn;
use store::record::start::StartColumn;
use store::record::state::VersionColumn;
use store::record::value::HoldingColumn;
use store::stored::{Cell, Stored};

/// The last change of each (node, member) among `changes`, by its sequence: whether the member stands in the node at the head.
fn last_of_each(changes: Vec<Change<Marked>>) -> Vec<Change<Marked>> {
    let mut last: BTreeMap<(Uuid, Member), Change<Marked>> = BTreeMap::new();
    for change in changes {
        let key = (change.node(), change.member());
        let later = match last.get(&key) {
            Some(held) => change.sequence() > held.sequence(),
            None => true,
        };
        if later {
            let _was = last.insert(key, change);
        }
    }
    last.into_values().collect()
}

/// Whether a last change leaves its member standing in its node.
fn stands(change: &Change<Marked>) -> bool {
    change.step().joins()
}

/// The scope must reach `unit` for any hop under it: the node unit's `NotGranted` otherwise.
fn reached(scope: &ReadScope, unit: Uuid) -> Result<(), Refusal> {
    if scope.reaches(unit) { Ok(()) } else { Err(Refusal::Node(node::refusal::Refusal::NotGranted)) }
}

/// The versions of one unit (`Head::versions_of`).
#[derive(Debug)]
pub struct UnitVersions {
    /// Every version it has had at the head.
    versions: Vec<VersionRow<Marked>>,
    /// The facts their transactions stated of it that the scope reads.
    stated: Vec<FactRow<Marked>>,
}

impl UnitVersions {
    /// The unit's versions and the facts their transactions stated, in the order the read selected them.
    #[must_use]
    pub fn into_parts(self) -> (Vec<VersionRow<Marked>>, Vec<FactRow<Marked>>) {
        (self.versions, self.stated)
    }
}

impl Head {
    /// The unit `unit` by its start row: none when the wall holds no such unit.
    ///
    /// # Errors
    /// The database's refusal and the refusal of a row whose tag fails.
    pub async fn unit(&mut self, unit: Uuid) -> Result<Unreached<Start<Marked>>, Refusal> {
        let rows = self.select(&Read::<Start<Marked>>::of()?.equals(StartColumn::Unit, Cell::Id(unit))).await?;
        Ok(Unreached::of(rows))
    }

    /// The units realized under the kind named `kind`, by their start rows (the read `units_of` makes).
    ///
    /// # Errors
    /// As `unit`.
    pub async fn units_of(&mut self, kind: &str) -> Result<Unreached<Start<Marked>>, Refusal> {
        let rows = self.select(&Read::<Start<Marked>>::of()?.equals(StartColumn::Kind, Cell::Text(String::from(kind)))).await?;
        Ok(Unreached::of(rows))
    }

    /// The start rows of `units`, each unit once: the kind each member of a node is realized under.
    ///
    /// # Errors
    /// As `unit`.
    pub async fn starts_among(&mut self, units: &[Uuid]) -> Result<Vec<Start<Marked>>, Refusal> {
        if units.is_empty() {
            return Ok(Vec::new());
        }
        self.select(&Read::<Start<Marked>>::of()?.among(StartColumn::Unit, units.iter().map(|unit| Cell::Id(*unit)).collect())).await
    }

    /// The node `node` by its own row: none when the wall holds no such node.
    ///
    /// # Errors
    /// As `unit`.
    pub async fn node(&mut self, node: Uuid) -> Result<Option<node::Header<Marked>>, Refusal> {
        let rows = self.headers_among(&[node]).await?;
        Ok(rows.into_iter().next())
    }

    /// The rows of `nodes`, each node once.
    ///
    /// # Errors
    /// As `unit`.
    pub async fn headers_among(&mut self, nodes: &[Uuid]) -> Result<Vec<node::Header<Marked>>, Refusal> {
        if nodes.is_empty() {
            return Ok(Vec::new());
        }
        self.select(&Read::<node::Header<Marked>>::of()?.among(store::node::Column::Id, nodes.iter().map(|node| Cell::Id(*node)).collect())).await
    }

    /// The nodes `unit` stands in at the head, each by its own row: the nodes whose last change of the unit joined it (the reverse of a
    /// node's members, as `unit_nodes` reads it). The scope must reach the unit, as the read of a unit's nodes asks.
    ///
    /// # Errors
    /// The node unit's `NotGranted` when the scope does not reach the unit; as `unit`.
    pub async fn nodes_of(&mut self, scope: &ReadScope, unit: Uuid) -> Result<Vec<node::Header<Marked>>, Refusal> {
        reached(scope, unit)?;
        let changes = self.select(&Read::<Change<Marked>>::of()?.equals(ChangeColumn::Reference(Atom::Record), Cell::Id(unit))).await?;
        let standing: Vec<Uuid> = last_of_each(changes).iter().filter(|change| stands(change)).map(Change::node).collect();
        self.headers_among(&standing).await
    }

    /// The members standing in `node` at the head, each by its last change: the members whose last change joined the node.
    ///
    /// # Errors
    /// As `unit`.
    pub async fn members_of(&mut self, node: Uuid) -> Result<Unreached<Change<Marked>>, Refusal> {
        let changes = self.select(&Read::<Change<Marked>>::of()?.equals(ChangeColumn::Node, Cell::Id(node))).await?;
        Ok(Unreached::of(last_of_each(changes).into_iter().filter(stands).collect()))
    }

    /// The facts `unit` holds at the head among `asked`, each the one line no later line of the unit and the attribute follows (the
    /// store's current-facts shape, `Lined::Facts.current_of`, the read `current_facts` makes), and only those the scope reads
    /// (`ReadScope::reads`). A sensitive value is the sealed bytes its row holds, as the facts read returns it.
    ///
    /// # Errors
    /// The node unit's `NotGranted` when the scope does not reach the unit; as `unit`.
    pub async fn facts_of(&mut self, scope: &ReadScope, unit: Uuid, asked: &[Uuid]) -> Result<Vec<FactRow<Marked>>, Refusal> {
        reached(scope, unit)?;
        let wall = self.wall;
        let in_facts = Expr::col((FactColumn::Table, FactColumn::Wall)).eq(Expr::val(Cell::Id(wall).value()));
        let columns = FactRow::<Marked>::columns().into_iter().map(IntoIden::into_iden);
        let rows: Vec<FactRow<Marked>> = self.work.select(Prepared::select(&Lined::Facts.current_of(wall, unit, columns, in_facts))?).await?;
        Ok(rows.into_iter().filter(|row| asked.contains(&row.attribute()) && scope.reads(row.attribute(), unit)).collect())
    }

    /// Every version `unit` has had at the head, and the facts their transactions stated of it that the scope reads (the read
    /// `unit_versions` makes).
    ///
    /// # Errors
    /// The node unit's `NotGranted` when the scope does not reach the unit; as `unit`.
    pub async fn versions_of(&mut self, scope: &ReadScope, unit: Uuid) -> Result<UnitVersions, Refusal> {
        reached(scope, unit)?;
        let versions = self.select(&Read::<VersionRow<Marked>>::of()?.equals(VersionColumn::Unit, Cell::Id(unit))).await?;
        let stated = self.select(&Read::<FactRow<Marked>>::of()?.equals(FactColumn::Unit, Cell::Id(unit))).await?;
        Ok(UnitVersions { versions, stated: stated.into_iter().filter(|row| scope.reads(row.attribute(), unit)).collect() })
    }

    /// The state of `unit` as it stood at the system time `instant`, by the as-of read's rule (`Walls::as_of`): the last version whose
    /// act's time is at or before it (`last_stood`), the state its chain's prefix rebuilds (`State::rebuilt`), held to the scope
    /// (`State::within`).
    ///
    /// # Errors
    /// The node unit's `NotGranted` when the scope does not reach the unit; `UnitUnknown` when the wall holds no such unit; the
    /// refusals of `State::rebuilt`; `TimeBeforeEpoch` for an instant before 1970; as `unit`.
    pub async fn as_of(&mut self, scope: &ReadScope, unit: Uuid, instant: i64) -> Result<AsOf, Refusal> {
        reached(scope, unit)?;
        if self.unit(unit).await?.is_empty() {
            return Err(Refusal::Record(RecordRefusal::UnitUnknown));
        }
        let versions = self.select(&Read::<VersionRow<Marked>>::of()?.equals(VersionColumn::Unit, Cell::Id(unit)).as_of(instant)?).await?;
        let Some(stood) = last_stood(&versions, instant) else { return Ok(AsOf::Absent) };
        let carried: Vec<Cell> = versions.iter().map(|row| Cell::Id(row.tx())).collect();
        let facts = self.select(&Read::<FactRow<Marked>>::of()?.equals(FactColumn::Unit, Cell::Id(unit)).among(FactColumn::Tx, carried.clone())).await?;
        let holdings = self.select(&Read::<HoldingRow<Marked>>::of()?.equals(HoldingColumn::Unit, Cell::Id(unit)).among(HoldingColumn::Tx, carried)).await?;
        let chosen = Chosen { version: stood, date: stood.time(), at: instant };
        let state = State::rebuilt(&chosen, &versions, &facts, &holdings)?.within(scope, unit);
        Ok(AsOf::Stood { version: stood.clone(), state })
    }
}
