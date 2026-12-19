//! Shapes a node's members from its membership rows.

use crate::answer::members::{ChangeAnswer, MemberAnswer, MembersAnswer};
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read as Marked;
use node::change::{Change, Step};
use node::member::{Atom, Member};
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

/// The name of an atom on the wire, each written once.
const fn atom_word(atom: Atom) -> &'static str {
    match atom {
        Atom::Record => "record",
        Atom::Trigger => "trigger",
        Atom::Action => "action",
        Atom::Transaction => "transaction",
        Atom::Node => "node",
    }
}

/// Whether a step joins.
pub(super) const fn joins(step: Step) -> bool {
    match step {
        Step::Join => true,
        Step::Leave => false,
    }
}

impl ChangeAnswer {
    /// The row `change`, made at `time`.
    fn of(change: &Change<Marked>, time: i64) -> Self {
        Self {
            transaction: change.transaction().to_string(),
            time,
            line: change.line(),
            joined: joins(change.step()),
            sequence: change.sequence(),
            place: change.place(),
            count_after: change.count_after(),
        }
    }
}

impl MembersAnswer {
    /// The members of `node`, realized under `kind` at `version`, from its membership rows `changes`, each row's time read from
    /// `times`, the time of the transaction that made it.
    ///
    /// # Errors
    /// `TransactionUnknown` for a row whose transaction has no time among `times`.
    pub fn of(node: Uuid, kind: &str, version: i64, changes: &[Change<Marked>], times: &BTreeMap<Uuid, i64>) -> Result<Self, Refusal> {
        let mut by_member: BTreeMap<Member, Vec<&Change<Marked>>> = BTreeMap::new();
        for change in changes {
            match by_member.entry(change.member()) {
                Entry::Vacant(vacant) => {
                    let _inserted = vacant.insert(vec![change]);
                }
                Entry::Occupied(mut held) => held.get_mut().push(change),
            }
        }
        let mut members = Vec::with_capacity(by_member.len());
        for (member, mut rows) in by_member {
            rows.sort_by_key(|row| row.sequence());
            let current = rows.last().is_some_and(|last| joins(last.step()));
            let mut shown = Vec::with_capacity(rows.len());
            for row in rows {
                let time = *times.get(&row.transaction()).ok_or(Refusal::TransactionUnknown)?;
                shown.push(ChangeAnswer::of(row, time));
            }
            members.push(MemberAnswer { atom: String::from(atom_word(member.atom())), member: member.id().to_string(), current, changes: shown });
        }
        Ok(Self { node: node.to_string(), kind: String::from(kind), version, members })
    }
}
