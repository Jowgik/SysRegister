//! The one place a sealed value is opened for use (design.md section 10; founder, 2026-11-27: "we need the same as supabase"): the
//! writer's memory holds a sensitive fact as the ciphertext its write path sealed (`Plan::sealed_fact`), the database login holder
//! sees only that, and the engine alone opens it, with the key of the value's own identity (`WrapKey::opened`). An opened value is
//! an `Opened`, a type of its own, read as the type its attribute is declared with, and is never stored: a rule judges it
//! (`Opening` as the plan's `Standing`), or a read of a granted key returns it. A value whose key the key service no longer holds is
//! refused by its own cause, never judged as the sealed bytes, a guess or nothing.

use crate::keys::{ValueId, WrapKey};
use crate::kind_rules::act_plan::{AssertedBy, Blocks, Declarer, InMeasure, Indexed, Pinning, Standing, Stated, Unopened};
use crate::kind_rules::kinds::JudgedUnder;
use crate::kind_rules::refusal::Rule;
use crate::memory::Memory;
use crate::memory::sealed::SealedAs;
use crate::refusal::Refusal;
use base::fact::{Fact, FactType, FactValue};
use base::id::Uuid;
use operators::rule::Headcount;
use record::fact::Stance;
use std::collections::{BTreeMap, BTreeSet};
use unit::unique::{Comparison, UniqueKey};

/// What the writer stands on, read with each sensitive value opened: the plan's `Standing` over the writer's memory, whose `fact` and
/// `opened_facts_of` give the plaintext a sealed fact states, and the cause when it cannot be opened.
#[derive(Debug)]
pub struct Opening<'a> {
    memory: &'a Memory,
    wrap: &'a WrapKey,
    sensitive: BTreeSet<Uuid>,
}

impl<'a> Opening<'a> {
    /// The standing of `memory`, a wall of the key `wrap`, with the values of the attributes its kinds in force mark sensitive opened.
    #[must_use]
    pub fn of(memory: &'a Memory, wrap: &'a WrapKey) -> Self {
        Self { memory, wrap, sensitive: memory.kinds().sensitive_attributes() }
    }

    /// The wall whose values are opened: the key's own.
    const fn wall(&self) -> Uuid {
        self.wrap.wall()
    }

    /// The current assertion of `attribute` of `holder` as the facts the rules read it: its stance and its value, opened when the
    /// attribute is sensitive and the row holds it sealed; the cause when it cannot be opened. None when nothing was ever stated.
    fn read(&self, holder: Uuid, attribute: Uuid) -> Option<(Stance, Result<FactValue, Unopened>)> {
        let SealedAs { stance, stored, identity } = self.memory.sealed_as(self.wall(), holder, attribute)?;
        match stance {
            Stance::Retract => return Some((stance, Ok(stored.clone()))),
            Stance::Assert => {}
        }
        if !self.sensitive.contains(&attribute) {
            return Some((stance, Ok(stored.clone())));
        }
        let declared = match self.declared(attribute) {
            Ok(declared) => declared,
            Err(unopened) => return Some((stance, Err(unopened))),
        };
        // A value written before its attribute was marked sensitive was stored as the type it is declared with: it is no sealed
        // value, and is read as stored. Any other value of a sensitive attribute is sealed bytes.
        if declared != FactType::Bytes && stored.fact_type() == declared {
            return Some((stance, Ok(stored.clone())));
        }
        let opened = match self.wrap.opened(&identity, stored) {
            Ok(opened) => opened,
            Err(refused) => return Some((stance, Err(Self::unopened(&refused)))),
        };
        Some((stance, opened.fact(&declared).map_err(|refused| Self::unopened(&refused))))
    }

    /// The type the wall's declaration of `attribute` gives its values.
    fn declared(&self, attribute: Uuid) -> Result<FactType, Unopened> {
        let terms = self.memory.terms(self.wall(), &[attribute], &[]).map_err(|_undeclared| Unopened::Unreadable)?;
        terms.fact_type_of(attribute).map_err(|_undeclared| Unopened::Unreadable)
    }

    /// Why the value was not opened: erased when the key service holds no key for it, unreadable for any other refusal.
    fn unopened(refused: &Refusal) -> Unopened {
        if matches!(refused, Refusal::ValueErased) { Unopened::Erased } else { Unopened::Unreadable }
    }

    /// The facts of `unit` now, each sensitive value opened: what a read of a granted key returns.
    ///
    /// # Errors
    /// `ValueErased` for the first value whose key the key service no longer holds; `ValueSealFailed` for the first that cannot be
    /// read for another reason.
    pub fn read_all(&self, unit: Uuid) -> Result<Vec<Fact>, Refusal> {
        self.opened_facts_of(unit).map_err(|unopened| match unopened {
            Unopened::Erased => Refusal::ValueErased,
            Unopened::Unreadable => Refusal::ValueSealFailed,
        })
    }
}

/// The right to read a sensitive value opened: the developer's secret key, the service role (founder, 2026-11-27: "agreed wtih
/// service role"). It is made only by `Walls::reader`, which proves a read against the keys the wall's own rows hold, so no other
/// reader, the portal's granted key among them, holds one. It names the wall it was proven for.
#[derive(Debug)]
pub struct ServiceRole {
    wall: Uuid,
    key: Uuid,
}

impl ServiceRole {
    /// The role of the secret key `key` of `wall`, made where a read was proven under a key of the wall's own rows.
    pub(crate) const fn of(wall: Uuid, key: Uuid) -> Self {
        Self { wall, key }
    }

    /// The wall the role was proven for.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The id of the secret key whose proof made the role.
    #[must_use]
    pub const fn key(&self) -> Uuid {
        self.key
    }

    /// The same role, if it is for `wall`.
    ///
    /// # Errors
    /// `ClaimOfAnotherWall` when the role was proven for another wall.
    pub(crate) fn for_wall(&self, wall: Uuid) -> Result<Self, Refusal> {
        if self.wall == wall { Ok(Self::of(wall, self.key)) } else { Err(Refusal::from(trigger::refusal::Refusal::ClaimOfAnotherWall)) }
    }
}

/// Who a proven read is: the service role, or a reader who is given the sealed bytes.
#[derive(Debug)]
pub enum Reader {
    /// A key of the wall's own rows signed the read: sensitive values are opened.
    Service(ServiceRole),
    /// Another key signed it, the portal's granted key among them: sensitive values stay the sealed bytes the rows hold.
    Ungranted,
}

/// A stored fact row of a unit as a read holds it: the transaction that made it, its attribute, the value as stored and its stance.
#[derive(Debug, Clone)]
pub struct SealedRow {
    tx: Uuid,
    attribute: Uuid,
    value: FactValue,
    stance: Stance,
}

impl SealedRow {
    /// The row `row` of a unit's facts.
    #[must_use]
    pub fn of<M>(row: &record::fact::FactRow<M>) -> Self {
        Self { tx: row.tx(), attribute: row.attribute(), value: row.value().clone(), stance: row.stance() }
    }
}

/// The sensitive values of a unit's fact rows, opened for the service role: by the transaction and the attribute of the row. It is
/// made only by `Opening::reveal`, holds plaintext, shows none in Debug, and is never stored.
pub struct Revealed {
    wall: Uuid,
    values: BTreeMap<(Uuid, Uuid), FactValue>,
}

impl Revealed {
    /// No value of `wall` opened: what a reader without the role is shown beside the rows.
    #[must_use]
    pub const fn nothing(wall: Uuid) -> Self {
        Self { wall, values: BTreeMap::new() }
    }

    /// The opened value of the row of `attribute` that `tx` stated, when the row held a sealed value.
    #[must_use]
    pub fn value(&self, tx: Uuid, attribute: Uuid) -> Option<&FactValue> {
        self.values.get(&(tx, attribute))
    }
}

impl std::fmt::Debug for Revealed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Revealed").field("wall", &self.wall).field("values",&self.values.len()).field("plain", &"redacted").finish()
    }
}

impl Opening<'_> {
    /// The sealed values among `rows`, the fact rows of `unit`, opened for `role`.
    ///
    /// # Errors
    /// `ClaimOfAnotherWall` when the role is another wall's; `ValueErased` for the first value whose key the key service no longer
    /// holds; `ValueSealFailed` for the first that cannot be read for another reason.
    pub fn reveal(&self, role: &ServiceRole, unit: Uuid, rows: &[SealedRow]) -> Result<Revealed, Refusal> {
        let wall = self.wall();
        let _same = role.for_wall(wall)?;
        let mut values = BTreeMap::new();
        for row in rows {
            match row.stance {
                Stance::Retract => continue,
                Stance::Assert => {}
            }
            if !self.sensitive.contains(&row.attribute) {
                continue;
            }
            let declared = self.declared(row.attribute).map_err(|_unreadable| Refusal::ValueSealFailed)?;
            if declared != FactType::Bytes && row.value.fact_type() == declared {
                continue;
            }
            let opened = self.wrap.opened(&ValueId::fact(wall, row.tx, unit, row.attribute), &row.value)?;
            let _first = values.insert((row.tx, row.attribute), opened.fact(&declared)?);
        }
        Ok(Revealed { wall, values })
    }
}

impl Standing for Opening<'_> {
    fn fact(&self, unit: Uuid, attribute: Uuid) -> Stated {
        match self.read(unit, attribute) {
            None => Stated::NeverStated,
            Some((Stance::Retract, _taken_back)) => Stated::TakenBack,
            Some((Stance::Assert, Ok(value))) => Stated::Holds(value),
            Some((Stance::Assert, Err(unopened))) => Stated::Sealed(unopened),
        }
    }

    /// The facts as stored, sealed ones sealed: the rules never read this; `opened_facts_of` is the facts they read.
    fn facts_of(&self, unit: Uuid) -> Vec<Fact> {
        self.memory.facts_of(unit)
    }

    fn opened_facts_of(&self, unit: Uuid) -> Result<Vec<Fact>, Unopened> {
        let mut opened = Vec::new();
        for stored in self.memory.facts_of(unit) {
            match self.fact(unit, stored.attribute()) {
                Stated::Holds(value) => opened.push(Fact::of(stored.attribute(), value)),
                Stated::Sealed(unopened) => return Err(unopened),
                // `facts_of` holds the asserted facts only, each stated.
                Stated::NeverStated | Stated::TakenBack => {}
            }
        }
        Ok(opened)
    }

    fn pin_of(&self, unit: Uuid) -> Pinning {
        Standing::pin_of(self.memory, unit)
    }

    fn nodes_pinned(&self, kind: &str) -> BTreeMap<Uuid, BTreeSet<Uuid>> {
        self.memory.nodes_pinned(kind)
    }

    fn members_of(&self, node: Uuid, kind: &str) -> BTreeSet<Uuid> {
        Standing::members_of(self.memory, node, kind)
    }

    fn is_member(&self, node: Uuid, member: Uuid) -> bool {
        self.memory.is_member(node, member)
    }

    /// The memory's own count, with each member whose state it holds sealed read opened.
    fn members_counted(&self, judged: &JudgedUnder<'_>, node: Uuid, kind: &str, without: &BTreeSet<Uuid>) -> Result<Headcount, Rule> {
        self.memory.heads_in(self, judged,node, kind, without)
    }

    /// The memory's own count, with each node whose state it holds sealed read opened.
    fn nodes_counted(&self, judged: &JudgedUnder<'_>, member: Uuid, kind: &str, without: &BTreeSet<Uuid>) -> Result<Headcount, Rule> {
        self.memory.nodes_in(self, judged,member, kind, without)
    }

    fn units_pinned(&self, kind: &str) -> Vec<Uuid> {
        self.memory.units_pinned(kind)
    }

    fn required_attributes(&self) -> Result<Vec<Uuid>, crate::cause::Cause> {
        self.memory.required_facts(self.wall())
    }

    /// The memory's own index, but of a sensitive attribute, whose values it holds sealed: every unit is read, and each value opened.
    fn indexed(&self, declarer: &Declarer, attribute: Uuid, comparison: &Comparison) -> Indexed<'_> {
        if self.sensitive.contains(&attribute) { Indexed::EveryUnit } else { self.memory.indexed(declarer, attribute, comparison) }
    }

    /// The memory's own index, but of a key naming a sensitive attribute, whose values it holds sealed: every unit is read, and each
    /// value opened.
    fn indexed_key(&self, declarer: &Declarer, key: &UniqueKey) -> Indexed<'_> {
        if key.attributes().any(|attribute| self.sensitive.contains(&attribute)) { Indexed::EveryUnit } else { self.memory.indexed_key(declarer, key) }
    }

    fn nodes_holding(&self, unit: Uuid) -> BTreeSet<Uuid> {
        self.memory.nodes_holding(unit)
    }

    fn agent_of(&self, unit: Uuid, attribute: Uuid) -> AssertedBy {
        self.memory.agent_of(unit, attribute)
    }

    fn holding_of(&self, unit: Uuid, measure: Uuid) -> InMeasure {
        self.memory.holding_of(unit, measure)
    }

    fn blocks_containing(&self, unit: Uuid) -> Blocks {
        self.memory.blocks_containing(unit)
    }
}
