//! A content as the first attempt of its ask would have named it.

use crate::command::changing::{Changed, Changing};
use crate::command::content::Content;
use crate::command::end::End;
use crate::command::expanded::Expanded;
use crate::declaration::end::Ending;
use crate::refusal::Refusal;
use base::id::Uuid;
use node::link::{Asked, Beginning};
use node::member::Member;
use std::collections::{BTreeMap, BTreeSet};

/// The ids the engine issues anew to each attempt of one ask, each with the id the first attempt had in its place: the transaction's,
/// and the ids of the nodes it begins, which are derived from it (`Beginning::id_under`).
#[derive(Debug)]
pub struct Renaming {
    issued: BTreeMap<Uuid, Uuid>,
    /// The first attempt's ids, which a retry that names one of them outside its own ids is told apart by.
    first: BTreeSet<Uuid>,
}

/// Why a content has no form under the first attempt's transaction.
#[derive(Debug)]
pub enum Unrenamed {
    /// It names an id of the first attempt beside its own, such as a node the first attempt began: the two are other asks, and
    /// renamed they would read as one.
    NamesTheFirst,
    /// An id or a part of it cannot be made again.
    Refused(Refusal),
}

impl From<Refusal> for Unrenamed {
    fn from(refused: Refusal) -> Self {
        Self::Refused(refused)
    }
}

impl From<node::refusal::Refusal> for Unrenamed {
    fn from(refused: node::refusal::Refusal) -> Self {
        Self::Refused(refused.into())
    }
}

impl From<crate::declaration::refusal::Refusal> for Unrenamed {
    fn from(refused: crate::declaration::refusal::Refusal) -> Self {
        Self::Refused(refused.into())
    }
}

impl Renaming {
    /// The ids of `content` under the first attempt's transaction `first`.
    ///
    /// # Errors
    /// The node unit's refusal of a derived id.
    fn of(content: &Content, first: Uuid) -> Result<Self, Refusal> {
        let own = content.transaction;
        let mut issued = BTreeMap::from([(own, first)]);
        for node in content.links.begun() {
            if node.tx() == own {
                let _same = issued.insert(node.id(), node.id_under(first)?);
            }
        }
        let first = issued.values().copied().collect();
        Ok(Self { issued, first })
    }

    /// The transaction or node id `named` as the first attempt had it: an id the engine issued to this attempt is the first's, and
    /// any other is itself.
    ///
    /// # Errors
    /// `NamesTheFirst` for an id of the first attempt that is not this attempt's own.
    fn id(&self, named: Uuid) -> Result<Uuid, Unrenamed> {
        match self.issued.get(&named) {
            Some(first) => Ok(*first),
            None if self.first.contains(&named) => Err(Unrenamed::NamesTheFirst),
            None => Ok(named),
        }
    }

    /// The member as the first attempt named it.
    ///
    /// # Errors
    /// As `id`.
    fn member(&self, member: &Member) -> Result<Member, Unrenamed> {
        match member {
            Member::Node(id) => Ok(Member::Node(self.id(*id)?)),
            Member::Transaction(id) => Ok(Member::Transaction(self.id(*id)?)),
            Member::Record(_) | Member::Trigger(_) | Member::Action(_) => Ok(member.clone()),
        }
    }

    /// The node as the first attempt began it: its id derived again from its transaction, its members as they were named.
    ///
    /// # Errors
    /// As `id`; `BeginningWithoutMember` for a node with no member; the node unit's refusal of its id.
    fn beginning(&self, node: &Beginning) -> Result<Beginning, Unrenamed> {
        let members = node.members().iter().map(|member| self.member(member)).collect::<Result<Vec<_>, _>>()?;
        let (first, others) = members.split_first().ok_or(Refusal::Node(node::refusal::Refusal::BeginningWithoutMember))?;
        Ok(Beginning::restored(node.wall(), self.id(node.tx())?, node.ordinal(), first.clone(), others, node.facts().to_vec(), node.under().clone())?)
    }

    /// The memberships as the first attempt asked them.
    ///
    /// # Errors
    /// As `beginning`.
    fn links(&self, links: &Asked) -> Result<Asked, Unrenamed> {
        let mut renamed = Asked::none();
        for (member, node, step) in links.steps() {
            renamed = renamed.restored_step(self.member(&member)?, self.id(node)?, step);
        }
        for node in links.begun() {
            renamed = renamed.beginning(self.beginning(node)?);
        }
        Ok(renamed)
    }

    /// The change as the first attempt named it.
    ///
    /// # Errors
    /// As `id`.
    fn changing(&self, change: &Changing) -> Result<Changing, Unrenamed> {
        let Changing { changed, facts } = change;
        let changed = match changed {
            Changed::Node(id) => Changed::Node(self.id(*id)?),
            Changed::Unit(_) => changed.clone(),
        };
        Ok(Changing { changed, facts: facts.clone() })
    }

    /// The end as the first attempt named it: the transaction of the declaration it ends.
    ///
    /// # Errors
    /// As `id`; the declaration's refusal of its line.
    fn ending(&self, end: &End) -> Result<End, Unrenamed> {
        match end {
            End::Fact(ending) => Ok(End::Fact(Ending::stored(self.id(ending.tx())?, ending.line())?)),
            End::Measure(ending) => Ok(End::Measure(Ending::stored(self.id(ending.tx())?, ending.line())?)),
        }
    }
}

impl Content {
    /// The content as the first attempt of its ask, whose transaction is `first`, would have named it: every transaction and node id
    /// the engine issued to this attempt is the first's, wherever the content names it, and every other part is unchanged. Each part is
    /// named with no rest pattern, so a part added to the content does not compile until it is said here whether it names such an id. A
    /// started unit's id stays as it is: a start does not say whether the engine issued it or the caller chose it
    /// (`Starting::of_version_as`), and a chosen one is part of the ask.
    ///
    /// # Errors
    /// `NamesTheFirst` for a content that names an id of the first attempt beside its own; the refusal of an id that cannot be derived.
    pub(super) fn under(&self, first: Uuid) -> Result<Self, Unrenamed> {
        let names = Renaming::of(self, first)?;
        let Self { expanded, transaction, reason, moves, starts, changes, declarations, endings, keyings, action_facts, transaction_facts, links, grants, founds, calling, reads, transaction_under, erasing } = self;
        let mut granted = BTreeMap::new();
        for (node, grant) in grants {
            let _first = granted.insert(names.id(*node)?, grant.clone());
        }
        let mut begun = Vec::with_capacity(expanded.len());
        for Expanded { node, target, kind } in expanded {
            begun.push(Expanded { node: names.id(*node)?, target: *target, kind: kind.clone() });
        }
        Ok(Self {
            expanded: begun,
            transaction: names.id(*transaction)?,
            reason: reason.clone(),
            moves: moves.clone(),
            starts: starts.clone(),
            changes: changes.iter().map(|change| names.changing(change)).collect::<Result<_, _>>()?,
            declarations: declarations.clone(),
            endings: endings.iter().map(|end| names.ending(end)).collect::<Result<_, _>>()?,
            keyings: keyings.clone(),
            action_facts: action_facts.clone(),
            transaction_facts: transaction_facts.clone(),
            links: names.links(links)?,
            grants: granted,
            founds: founds.clone(),
            calling: calling.clone(),
            reads: reads.clone(),
            transaction_under: transaction_under.clone(),
            erasing: erasing.clone(),
        })
    }
}
