//! A node begun, in a stored command's bytes.

use super::beginning::Beginning;
use crate::fact::Ask;
use crate::member::Member;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};
use record::start::{Pinned, Under};

/// A node begun as a stored command holds it: the wall, the transaction and the position its id is derived for, never the id, which
/// `restored` derives again; its members, its facts, and the kind it is realized under, named at its version (`Pinned`).
impl Part for Beginning {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.id(self.wall);
        put.id(self.tx);
        put.count(self.position);
        self.members.put(put);
        self.facts.put(put);
        self.under.pinned().put(put);
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let (wall, tx, position) = (take.id()?, take.id()?, take.count()?);
        let members = Vec::<Member>::take(take)?;
        let facts = Vec::<Ask>::take(take)?;
        let pinned = Pinned::take(take)?;
        let (first, others) = members.split_first().ok_or_else(|| T::named(Refusal::BeginningWithoutMember, Refusal::SentBeginningWithoutMember))?;
        Self::restored(wall, tx, position, first.clone(), others, facts, Under::of(pinned.name(), pinned.version())?)
    }
}
