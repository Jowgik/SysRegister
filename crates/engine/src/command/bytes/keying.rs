//! The stored form of a key change.

use crate::command::keying::Keying;
use crate::recorded::fault::Fault;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};
use trigger::key::PublicKey;

// The case number a stored command and its hash write for a key change: one table, read back by `from_number`.
base::numbered!(data Keying, number, KeyingCase, Fault::CaseUnknown, Keying::Begin(_) = 1 as Begin, Keying::End(_) = 2 as End);

/// A key change, one case each: a public key begins (1), or the key of an id ends (2).
impl Part for Keying {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.number(self.number());
        match self {
            Self::Begin(public) => public.put(put),
            Self::End(key) => put.id(*key),
        }
    }

    fn take(take: &mut &[u8]) -> Result<Self, Refusal> {
        match KeyingCase::from_number(take.number()?)? {
            KeyingCase::Begin => Ok(Self::Begin(Box::new(PublicKey::take(take)?))),
            KeyingCase::End => Ok(Self::End(take.id()?)),
        }
    }
}
