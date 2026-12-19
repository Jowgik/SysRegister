//! The bytes a move's act states a declaring act by.

use crate::kind_rules::declaring::whole::Declaring;
use crate::kind_rules::refusal::Rule;
use action::Action;
use base::codec::{Part, Take};
use base::mark::Read;
use seal::block::Stored;
use seal::tree::Proof;

impl Declaring {
    /// The bytes the move's act states it by, each part by its own codec in its own crate (`base::codec::Part`): the action, the
    /// block, the proof, then the signature's 64 bytes.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        self.action.put(&mut out);
        self.block.put(&mut out);
        self.proof.put(&mut out);
        out.extend_from_slice(&self.signature);
        out
    }

    /// The declaring act the bytes of `encode` hold, each part read by its own codec. The action's leaf is held to its fields and
    /// facts by the action's own codec, so what is read is what the leaf covers.
    ///
    /// # Errors
    /// `Action` for an action the action unit refuses (its leaf, or the codec's `BodyMalformed` passed up whole); `Seal` for a block or
    /// a proof the seal refuses; the codec's `BodyMalformed` for a signature cut short or bytes left over.
    pub fn decode(bytes: &[u8]) -> Result<Self, Rule> {
        let mut rest: &[u8] = bytes;
        let action = Action::<Read>::take(&mut rest).map_err(Rule::Action)?;
        let block = Stored::take(&mut rest).map_err(Rule::Seal)?;
        let proof = Proof::take(&mut rest).map_err(Rule::Seal)?;
        let signature = rest.fixed::<64>()?;
        rest.end()?;
        Ok(Self { action, block, proof, signature })
    }
}
