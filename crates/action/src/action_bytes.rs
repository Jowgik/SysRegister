//! The bytes that carry an action read back.

use crate::action_row::Row;
use crate::action_unit::Action;
use crate::fields::Fields;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};
use base::fact::Fact;
use base::mark::Read;
use record::start::Under;

/// An action read back as the bytes that carry it (a declaring act a move carries): its fields in their fixed order, the kind it is
/// realized under at its version (`Pinned`), its leaf, then its facts. `take` holds the leaf to the fields and the facts
/// (`Row::assemble`), so what is read is what the leaf covers.
impl Part for Action<Read> {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        for id in [self.wall, self.id, self.trigger, self.node] {
            put.id(id);
        }
        put.number(self.time);
        put.id(self.transaction);
        self.under.pinned().put(put);
        put.extend_from_slice(&self.leaf);
        self.facts.put(put);
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let (wall, id, trigger, node) = (take.id()?, take.id()?, take.id()?, take.id()?);
        let (time, transaction) = (take.number()?, take.id()?);
        let pinned = record::start::Pinned::take(take)?;
        let leaf = take.fixed::<32>()?;
        let facts = Vec::<Fact>::take(take)?;
        let under = Under::of(pinned.name(), pinned.version())?;
        Row::<Read>::stored(Fields::new(wall, id, trigger, node, time, transaction, under), leaf)?.assemble(facts)
    }
}
