//! Checks a command's signature in its caller's task.

use super::precheck::Precheck;
use crate::command::{Command, Sent, Started, Unparsed};
use trigger::key::KeySet;

/// A command as its caller's task hands it to the writer: its trigger made from its own hash and its signature checked against `keys`,
/// the wall's origin keys as the writer last published them. The check does not depend on the wall's state, and it is the whole cost
/// of a proof, so it is made here, in parallel across callers, and the writer's one line holds it to the keys and the time it decides
/// at (`proved`), each refusal the check met at its own step of the proof (`trigger::claim::Signature`). A command whose hash cannot
/// be made, or whose trigger cannot be made, is refused with that refusal: the first two steps of the whole proof
/// (`Presented::verify`, `Presented::signed`), which depend on nothing but the command. A trigger whose signed hash is not the
/// command's is proven whole, so it is refused at the step after the signature (`CommandHashMismatch`); a trigger the writer started
/// has none to check.
impl Sent {
    /// This command as it arrives (see above): checked where it can be, refused at a step that depends on the command alone, or
    /// handed on whole. A written command keeps its form: its body is the record, so it is never made a delivered command.
    pub(super) fn arrived(self, keys: &KeySet) -> Arrived<Self> {
        match self {
            Self::Made(command) => {
                let Arrived { command, checked } = command.arrived(keys);
                Arrived { command: Self::from(command), checked }
            }
            Self::Written(unparsed) => {
                let checked = unparsed.arrived(keys);
                Arrived { command: Self::Written(unparsed), checked }
            }
        }
    }
}

/// A command as it arrives, with the check its caller's task made of it.
#[derive(Debug)]
pub struct Arrived<C> {
    /// The command.
    pub(super) command: C,
    /// What its check came to.
    pub(super) checked: Precheck,
}

impl Unparsed {
    /// The check of this written command's trigger, made where it arrived: its claim must sign its body's hash, and then its
    /// signature is checked against `keys`.
    fn arrived(&self, keys: &KeySet) -> Precheck {
        let hash = match self.hash() {
            Ok(hash) => hash,
            Err(refusal) => return Precheck::Refused(refusal.into()),
        };
        let received = self.received();
        if received.claim().payload() != hash {
            return Precheck::Whole;
        }
        Precheck::Checked(Box::new(received.clone().checked(keys)))
    }
}

impl Command {
    /// This command as it arrives (see above): checked where it can be, refused at a step that depends on the command alone, or
    /// handed on whole.
    fn arrived(self, keys: &KeySet) -> Arrived<Self> {
        if let Started::ByKind(_initiated) = self.started() {
            return Arrived { command: self, checked: Precheck::Whole };
        }
        let hash = match self.presented_hash() {
            Ok(hash) => hash,
            Err(refusal) => return Arrived { command: self, checked: Precheck::Refused(refusal.into()) },
        };
        let received = match self.signed() {
            Ok(received) => received,
            Err(refusal) => return Arrived { command: self, checked: Precheck::Refused(refusal) },
        };
        if received.claim().payload() != hash {
            return Arrived { command: self, checked: Precheck::Whole };
        }
        let checked = received.clone().checked(keys);
        Arrived { command: self.delivered(received), checked: Precheck::Checked(Box::new(checked)) }
    }
}
