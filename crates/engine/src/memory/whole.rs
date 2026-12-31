//! Everything the writer's memory holds of its wall.

use super::census::Census;
use super::node_rows::NodeRows;
use super::refusals::Refusals;
use super::staged::Staging;
use crate::acts::Used;
use crate::declaration::fact::FactDeclarationRow;
use crate::declared::Declared;
use crate::kind_rules::act_plan::{Declarer, Marked};
use unit::unique::UniqueKey;
use crate::kind_rules::kinds::WallKinds;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use node::member::Member;
use node::roster::Roster;
use record::fact::FactRow;
use record::refusal::Refusal as RecordRefusal;
use record::start::Start;
use record::state::Version;
use record::value::Holding;
use seal::wall_root::WallRoot;
use std::collections::{BTreeMap, BTreeSet};
use trigger::key::{KeyEndRow, KeyRow};

// What memory holds it read back or kept once written: every row here is a read row (`base::mark::Read`). The rows an act lends
// are kept by `keep` and `keep_rows` as the read rows the store now holds (`kept`).

/// The wall's memberships and grant nodes, as the writer holds them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memory {
    pub(super) wall: Uuid,
    pub(super) roster: Roster,
    /// How many members each node holds, and how many nodes each member is in, by kind and state (ADR 0020, decision 5): `roster` read
    /// with `starts`, `node_headers`, `facts`, `node_rows` and `kinds`, kept with them by `absorb`, `count_act` and `keep_kinds`.
    pub(super) census: Census,
    pub(super) grants: BTreeMap<Uuid, crate::grant::Row<Read>>,
    pub(super) wall_root: WallRoot,
    pub(super) starts: BTreeMap<Uuid, Start<Read>>,
    pub(super) versions: BTreeMap<Uuid, Result<Version, RecordRefusal>>,
    pub(super) facts: BTreeMap<(Uuid, Uuid), FactRow<Read>>,
    /// The units with a last fact row of each attribute, by attribute: the keys of `facts` read the other way, kept with them by
    /// `keep_fact`, their one door.
    pub(super) stating: BTreeMap<Uuid, BTreeSet<Uuid>>,
    /// The units of each kind, by the kind's name: `starts` read by the kind each pins, kept with it by `keep_start`.
    pub(super) kind_units: BTreeMap<String, BTreeSet<Uuid>>,
    /// The nodes of each kind, by the kind's name: `node_headers` read by the kind each pins, kept with it by `keep_header`.
    pub(super) kind_nodes: BTreeMap<String, BTreeSet<Uuid>>,
    /// The units of each unique key by the tuple they state: for each declaration a unit of the wall is under, each ordered key it
    /// declares (docs/design.md 4.3: the writer's check in memory, "with no claim table and no store index"). It is `starts`, `facts`
    /// and `kinds` read the other way, kept with them by `keep_start`, `keep_fact` and `keep_kinds`. A declaration that marks nothing
    /// is held with no key.
    pub(super) unique: BTreeMap<Declarer, BTreeMap<UniqueKey, Marked>>,
    pub(super) holdings: BTreeMap<(Uuid, Uuid), Holding>,
    pub(super) refusals: Refusals,
    pub(super) used: Used,
    pub(super) staged: Staging,
    pub(super) key_rows: Vec<KeyRow<Read>>,
    pub(super) key_ends: Vec<KeyEndRow<Read>>,
    pub(super) declared: Declared,
    pub(super) measured: BTreeMap<Uuid, record::value::HoldingRow<Read>>,
    pub(super) node_headers: BTreeMap<Uuid, node::Header<Read>>,
    pub(super) node_rows: BTreeMap<Uuid, NodeRows>,
    pub(super) act_nodes: BTreeSet<Uuid>,
    pub(super) atoms: BTreeSet<Member>,
    pub(super) owners: BTreeMap<Uuid, Uuid>,
    /// The agent of each transaction the wall holds, read through its trigger: the one home of "who asserted this fact" for the rules.
    pub(super) agents: BTreeMap<Uuid, Uuid>,
    pub(super) kinds: WallKinds,
    /// The declarations the engine holds for the wall with no act of their own: the attributes a unit states its kind by and the
    /// six an act carries a kind version by. Of the wall's id and constants alone, so they are no row (`Self::built_in_of`); by attribute.
    pub(super) built_in: BTreeMap<Uuid, FactDeclarationRow<Read>>,
}

impl Memory {
    /// The memory of a wall before it is loaded: nothing held. The writer replaces it by `load` before it takes a command.
    ///
    /// # Errors
    /// The abstract unit's refusal from the hash of an empty tree.
    pub fn empty(wall: Uuid) -> Result<Self, Refusal> {
        Ok(Self {
            wall,
            roster: Roster::empty(wall),
            census: Census::none(),
            grants: BTreeMap::new(),
            wall_root: WallRoot::new()?,
            starts: BTreeMap::new(),
            versions: BTreeMap::new(),
            facts: BTreeMap::new(),
            stating: BTreeMap::new(),
            kind_units: BTreeMap::new(),
            kind_nodes: BTreeMap::new(),
            unique: BTreeMap::new(),
            holdings: BTreeMap::new(),
            refusals: Refusals::none(),
            used: Used::none(),
            staged: Staging::Nothing,
            key_rows: Vec::new(),
            key_ends: Vec::new(),
            declared: Declared::none(),
            measured: BTreeMap::new(),
            node_headers: BTreeMap::new(),
            node_rows: BTreeMap::new(),
            act_nodes: BTreeSet::new(),
            atoms: BTreeSet::new(),
            owners: BTreeMap::new(),
            agents: BTreeMap::new(),
            kinds: WallKinds::of(wall),
            built_in: Self::built_in_of(wall)?,
        })
    }

    /// The wall this memory holds.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The kinds in force in the wall, held in memory and read by every act's judge.
    #[must_use]
    pub const fn kinds(&self) -> &WallKinds {
        &self.kinds
    }

    /// The agent of the act of the transaction `tx`, read through its trigger.
    ///
    /// # Errors
    /// `StoredTriggerGone` for a transaction whose trigger memory does not hold.
    pub(crate) fn acted_by(&self, tx: Uuid) -> Result<Uuid, Refusal> {
        self.agents.get(&tx).copied().ok_or(Refusal::StoredTriggerGone)
    }

    /// The trigger ids and custom keys the wall used.
    #[must_use]
    pub const fn used(&self) -> &Used {
        &self.used
    }

    /// The current memberships.
    #[must_use]
    pub const fn roster(&self) -> &Roster {
        &self.roster
    }

    /// The units of each kind, by the kind's name: what a count of the wall's units reads, never the database.
    #[must_use]
    pub const fn units_by_kind(&self) -> &BTreeMap<String, BTreeSet<Uuid>> {
        &self.kind_units
    }

    /// The wall's root as the writer holds it.
    #[must_use]
    pub const fn wall_root(&self) -> &WallRoot {
        &self.wall_root
    }
}
