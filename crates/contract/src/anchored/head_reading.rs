//! Reads a signed head back from its answer.

use crate::anchored::head::HeadAnswer;
use crate::refusal::Refusal;
use crate::wire::bytes;
use seal::head::SignedHead;

impl HeadAnswer {
    /// The signed head this answer shows, read back by the seal's one parse (`SignedHead::parse`): the inverse of `of`. Its signature is
    /// not checked here; `SignedHead::published` checks it against the sealer's key.
    ///
    /// # Errors
    /// The abstract unit's refusal of the wall's id; `NotBase64` for a head or signature that is not base64; the seal's
    /// `SequenceNotPositive`, `LeafNotThirtyTwoBytes` or `SignatureNotSixtyFourBytes`, through the engine.
    pub fn signed(&self) -> Result<SignedHead, Refusal> {
        let wall = base::id::parse(&self.wall)?;
        SignedHead::parse(wall, self.number, &bytes(&self.head)?, &bytes(&self.signature)?).map_err(|refused| Refusal::from(engine::refusal::Refusal::from(refused)))
    }
}
