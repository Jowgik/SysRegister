//! A node a request begins.

use super::held::Held;
use super::meeting::Meeting;
use crate::fact::Ask;
use crate::member::Member;
use crate::refusal::Refusal;
use base::id::{self, Uuid};
use base::leaf::Field;
use base::refusal::Refusal as UnitRefusal;
use record::start::Under;
use std::collections::BTreeSet;

/// A node a request begins, realized under its kind: its id issued here, the facts it is asked to state (`Ask`, unchecked), and the members that join it in the same
/// transaction. It is made by its first member, so a node with no member cannot be asked for. It is a node the caller may name at once, to join units to it or to join it to another node. Whether
/// it is a grant node is the engine's (`engine::grant`): a node names no operation and no grant. It holds the wall, the
/// transaction and the position its id is derived from, never an id given to it, so no node is asked for under an id a caller
/// chose (`derived` is the id's one maker). Its first members are held in the order asked with the same members keyed beside
/// them (`joined`), both written by its two doors alone (`restored`, `with`), so the order is the request's and whether a member
/// joins it is one keyed read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beginning {
    pub(super) wall: Uuid,
    pub(super) tx: Uuid,
    pub(super) position: usize,
    pub(super) id: Uuid,
    pub(super) facts: Vec<Ask>,
    pub(super) members: Vec<Member>,
    pub(super) joined: BTreeSet<Member>,
    pub(super) under: Under,
}

/// The tag of the seed a begun node's id is derived from.
const BEGUN_TAG: &str = "node.begun";

impl Beginning {
    /// The id of the node begun at `position` among the nodes the transaction `tx` of `wall` begins: a version 7 whose time
    /// field is the transaction id's and whose other bits are the leaf of the wall, the transaction and the position
    /// (`id::derived`). Its one home: `Beginning::restored` gives it, and `Beginning::by` through it, `Asked::admit` holds every
    /// node begun to it.
    pub(super) fn derived(wall: Uuid, tx: Uuid, position: usize) -> Result<Uuid, UnitRefusal> {
        id::derived(BEGUN_TAG, &[Field::Id(wall), Field::Id(tx), Field::count(position)?], id::micros(tx)?)
    }

    /// The id this node takes when the transaction `tx` begins it at the same wall and position: what a retry's node is named by
    /// under the first attempt's transaction (founder-rulings.md#transaction, answer 4).
    ///
    /// # Errors
    /// The abstract unit's refusal of the leaf or the id.
    pub fn id_under(&self, tx: Uuid) -> Result<Uuid, Refusal> {
        Ok(Self::derived(self.wall, tx, self.position)?)
    }

    /// A node begun by `first`, which joins it, as the node at `position` (from 0, in the order asked) among those the
    /// transaction `tx` of `wall` begins. Its id is derived from the three (`derived`), never chosen: the engine refuses a
    /// node whose id is not the one its wall, transaction and position give (`Asked::admit`).
    ///
    /// It is realized under `under`, its kind and the version of it: every node has a kind (design.md section 4), so a node
    /// is not begun without one and the kind is not an `Option`.
    ///
    /// # Errors
    /// The abstract unit's refusal of the leaf or the id.
    pub fn by(wall: Uuid, tx: Uuid, position: usize, first: &impl Held, under: Under) -> Result<Self, Refusal> {
        Self::restored(wall, tx, position, first.member(), &[], Vec::new(), under)
    }

    /// `member` joins the node as it begins.
    #[must_use]
    pub fn with(mut self, member: &impl Held) -> Self {
        let member = member.member();
        let _new = self.joined.insert(member.clone());
        self.members.push(member);
        self
    }

    /// The node is asked to state this fact: `Asked::admit` takes only the checked fact the engine's declaration check makes of it.
    #[must_use]
    pub fn stating(mut self, fact: Ask) -> Self {
        self.facts.push(fact);
        self
    }

    /// The facts the node states.
    #[must_use]
    pub fn facts(&self) -> &[Ask] {
        &self.facts
    }

    /// The node's id.
    #[must_use]
    pub const fn id(&self) -> Uuid {
        self.id
    }

    /// The wall the id is derived for.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The transaction the id is derived for.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// The position, among the nodes the transaction begins, the id is derived for.
    #[must_use]
    pub const fn position(&self) -> usize {
        self.position
    }

    /// The position, among the nodes the transaction begins, the id is derived for, under a name the engine's stored form calls
    /// without the finder method name ban 19 refuses.
    #[must_use]
    pub const fn ordinal(&self) -> usize {
        self.position
    }

    /// What the node is realized under: its kind and the version of it, a property of the node held once.
    #[must_use]
    pub const fn under(&self) -> &Under {
        &self.under
    }

    /// The members that join the node as it begins, in the order asked.
    #[must_use]
    pub fn members(&self) -> &[Member] {
        &self.members
    }

    /// Whether `member` joins the node as it begins: the one read of a member among the node's first members, by its key.
    #[must_use]
    pub fn begins_with(&self, member: &Member) -> bool {
        self.joined.contains(member)
    }

    /// A node begun by a stored command (recorded, design.md section 9): the wall, the transaction and the position its id was
    /// derived for then, its first member and the others, and its facts. The id is derived again here (`derived`), never
    /// read, so a stored command gives back the node its caller asked and no other.
    ///
    /// # Errors
    /// The abstract unit's refusal of the leaf or the id.
    pub fn restored(wall: Uuid, tx: Uuid, position: usize, first: Member, others: &[Member], facts: Vec<Ask>, under: Under) -> Result<Self, Refusal> {
        let mut members = vec![first];
        members.extend_from_slice(others);
        let joined = members.iter().cloned().collect();
        Ok(Self { wall, tx, position, id: Self::derived(wall, tx, position)?, facts, members, joined, under })
    }
}

impl Meeting for Beginning {
    fn node(&self) -> Uuid {
        self.id
    }
}

impl Held for Beginning {
    fn member(&self) -> Member {
        Member::Node(self.id)
    }
}
