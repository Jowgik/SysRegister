//! The stored form of a key change.

use crate::command::keying::Keying;
use crate::recorded::fault::Fault;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};
use trigger::key::{KeyMeta, PublicKey};

// The case number a stored command and its hash write for a key change: one table, read back by `from_number`.
base::numbered!(data Keying, number, KeyingCase, Fault::CaseUnknown | SentCaseUnknown, Keying::Begin(_) = 1 as Begin, Keying::End(_) = 2 as End, Keying::Named { .. } = 3 as Named);

/// A key change, one case each: a public key begins (1), or the key of an id ends (2).
impl Part for Keying {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.number(self.number());
        match self {
            Self::Begin(public) => public.put(put),
            Self::End(key) => put.id(*key),
            Self::Named { public, meta } => {
                public.put(put);
                meta.put(put);
            }
        }
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        match KeyingCase::taken::<T>(take.number()?)? {
            KeyingCase::Begin => Ok(Self::Begin(Box::new(PublicKey::take(take)?))),
            KeyingCase::End => Ok(Self::End(take.id()?)),
            KeyingCase::Named => Ok(Self::Named { public: Box::new(PublicKey::take(take)?), meta: Box::new(KeyMeta::take(take)?) }),
        }
    }
}
