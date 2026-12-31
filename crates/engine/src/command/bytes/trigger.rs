//! The trigger a stored command holds.

use crate::command::initiated::Initiated;
use crate::command::origination::Origination;
use crate::command::unparsed::Unparsed;
use crate::recorded::fault::Fault;
use crate::refusal::Refusal;
use base::codec::{Part, Take};
use trigger::claim::Received;

// The case number a stored command writes for its trigger: one table, read back by `from_number`. A trigger is stored as one of
// two: signed by an origin, the claim and its signature whole (a command that signs, once signed, and one delivered signed alike),
// or started by the writer for a kind.
// A third, a trigger signed over the exact bytes of a developer's body (3): its claim and proof, the body's bytes and the ids its parse
// issued, and nothing of the command, which the body says again when it is parsed with those ids. Rows of the first two cases read as
// they always did.
base::numbered!(data Origination, number, OriginationCase, Fault::CaseUnknown | SentCaseUnknown, Origination::Signs(_) | Origination::Delivered(_) = 1 as Signed, Origination::Initiated(_) = 2 as Initiated, Origination::Written(_) = 3 as Written);

/// The trigger a stored command held: one of a command that holds its content, or one signed over a body, which holds none.
#[derive(Debug)]
pub enum Trigger {
    /// A trigger of a command whose other parts follow it in the bytes.
    Held(Origination),
    /// A trigger signed over a body: the whole of the stored command.
    Written(Box<Unparsed>),
}

impl Trigger {
    /// The trigger a stored command held, one case each: signed by an origin (1), read back as the trigger delivered signed,
    /// started by the writer for a kind (2), or signed over a body (3), read back with the ids its parse issued.
    pub(super) fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        match OriginationCase::taken::<T>(take.number()?)? {
            OriginationCase::Signed => Ok(Self::Held(Origination::Delivered(Box::new(Received::take(take)?)))),
            OriginationCase::Initiated => Ok(Self::Held(Origination::Initiated(Box::new(Initiated::take(take)?)))),
            OriginationCase::Written => {
                let received = Received::take(take)?;
                let body = take.bytes()?.to_vec();
                let mut ids = Vec::new();
                for _each in 0..take.count()? {
                    ids.push(take.id()?);
                }
                Ok(Self::Written(Box::new(Unparsed::restored(received, body, ids))))
            }
        }
    }
}
