//! The message a proof is over.

use super::said::Claim;
use base::id::Uuid;
use base::leaf::{Domain, Field};
use base::refusal::Refusal as UnitRefusal;

/// Names this encoding, so a proof of another purpose or version can never be read as this one.
const MESSAGE_TAG: &str = "jowgik.trigger.proof.3";

impl Claim {
    /// The leaf of every field of the claim and the key that signs it: the message the proof is over.
    pub(super) fn message(&self, key: Uuid) -> Result<[u8; 32], UnitRefusal> {
        let fields = [
            Field::Text(MESSAGE_TAG.into()),
            Field::Id(self.wall),
            Field::Id(self.id),
            Field::Id(self.origin),
            Field::Id(key),
            Field::Id(self.agent),
            Field::Id(self.action),
            Field::Leaf(self.payload),
            self.custom.field(),
        ];
        Domain::Trigger.leaf(&fields)
    }
}
