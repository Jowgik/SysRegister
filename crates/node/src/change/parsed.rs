//! The making of one request's membership changes.

use super::changes::Changes;
use super::membership::Change;
use super::numbered::Numbered;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Lent;
use record::line;
use std::marker::PhantomData;

impl Changes {
    /// The changes the roster numbered for one request, given a line each in the order given. Private to this crate: only
    /// `Linked::into_parts` makes changes, from the one request it holds, whose list `Roster::admit` made; `admit` is the one
    /// home of `ChangeRepeated` for a request (crates/node/src/roster.rs), so no membership reaches here twice.
    ///
    /// # Errors
    /// The record unit's `LineOverflow`; a refusal of the abstract unit when a leaf cannot be made.
    pub(crate) fn parse(wall: Uuid, transaction: Uuid, numbered: Vec<Numbered>) -> Result<Self, Refusal> {
        let mut items = Vec::with_capacity(numbered.len());
        let mut line = line::FIRST;
        for each in numbered {
            let leaf = Change::<Lent>::leaf_of(wall, transaction, line, each.clone())?;
            items.push(Change {
                wall,
                transaction,
                line,
                node: each.node,
                member: each.member,
                step: each.step,
                sequence: each.sequence,
                place: each.place,
                count_after: each.count_after,
                leaf,
                mark: PhantomData,
            });
            line = line::next(line)?;
        }
        Ok(Self { wall, transaction, items })
    }
}
