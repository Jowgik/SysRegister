//! The read of a wall's signed head.

use crate::refusal::Refusal;
use crate::walls::door::Walls;
use crate::writer::Writer;
use seal::head::Anchored;

impl Walls {
    /// The signed head of the wall `by` serves at `number`, as the head store holds it, once it is the wall's, at that number and
    /// signed by the sealer's key: the one reader of the head store a caller outside the engine has (the front's route of a wall's
    /// signed heads, and `declaring`'s signature). `Anchored::Nothing` when the store holds none at that number.
    ///
    /// # Errors
    /// `PublishUnreachable` when the store cannot be reached; `OfAnotherWall`, `HeadOfAnotherNumber` or `HeadSignatureRefused`
    /// (through the seal's refusal, `SignedHead::held_at`) for a head the store answers that is not the one asked for.
    pub async fn signed_head(&self, by: &Writer, number: i64) -> Result<Anchored, Refusal> {
        let anchored = self.anchor.heads().at(by.wall(), number).await?;
        match &anchored {
            Anchored::Nothing => {}
            Anchored::Latest(head) => {
                let _published = head.held_at(by.wall(), number, self.anchor.key())?;
            }
        }
        Ok(anchored)
    }
}
