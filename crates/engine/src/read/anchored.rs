//! Checks a block against the sealer's anchored head.

use crate::refusal::Refusal;
use crate::walls::Walls;
use crate::writer::Writer;
use seal::head::{Anchored, Head, SignedHead};

impl Walls {
    /// The sealer's head of `block` as the head store anchors it at the block's number (`signed_head`: the wall's, at that number,
    /// signed by the sealer), once the signature holds over the stored block's own head: a store that holds no head there is no head
    /// at the date, and a head the stored block does not carry is refused.
    ///
    /// # Errors
    /// `NoHeadAtDate` when the store holds no head at the block's number; `HeadSignatureRefused` when the sealer's signature does not
    /// hold over the block's head; the refusals of `signed_head`.
    pub(super) async fn anchored(&self, by: &Writer, block: &seal::block::Block) -> Result<SignedHead, Refusal> {
        match self.signed_head(by, block.sequence()).await? {
            Anchored::Latest(signed) => {
                let _published = SignedHead::signed(Head::of(block), signed.signature()).published(self.anchor().key())?;
                Ok(signed)
            }
            Anchored::Nothing => Err(Refusal::NoHeadAtDate),
        }
    }
}
