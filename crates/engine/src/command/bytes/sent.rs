//! A sent command read back from its stored bytes.

use crate::command::bytes::trigger::Trigger;
use crate::command::sent::Sent;
use crate::command::whole::Command;
use crate::refusal::Refusal;
use base::codec::Take;

impl Sent {
    /// The command the stored bytes are of, whole or written: a command signed over a body is read back as it is stored, its claim, its
    /// body and the ids its first parse issued, with no content, which the writer's parse makes in its turn.
    ///
    /// # Errors
    /// The refusals of `Command::decode`, but `BodyNeedsKinds`; the codec's `BodyMalformed` for a written command's bytes cut short or
    /// left over.
    pub fn decode(bytes: &[u8]) -> Result<Self, Refusal> {
        if let Some((stored, inner)) = super::envelope::unwrap::<&[u8]>(bytes)? {
            return match Self::decode(inner)? {
                Self::Made(command) => {
                    let made = *command;
                    Ok(Self::Made(Box::new(made.with_stored(stored))))
                }
                Self::Written(unparsed) => {
                    let body = *unparsed;
                    Ok(Self::Written(Box::new(body.with_stored(stored))))
                }
            };
        }
        let mut take: &[u8] = bytes;
        match Trigger::take(&mut take)? {
            Trigger::Held(origination) => Ok(Self::from(Command::decoded(origination, take)?)),
            Trigger::Written(unparsed) => {
                take.end()?;
                Ok(Self::Written(unparsed))
            }
        }
    }
}
