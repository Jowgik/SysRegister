//! The sealing of a wall's log.

use super::outcome::Outcome;
use super::signer::{sign, Sealer};
use crate::store::HeadWriter;
use ed25519_dalek::SigningKey;
use seal::head::Head;
use seal::publish::Publication;
use seal::refusal::Refusal;
use seal::verify::{Chain, Verdict};

impl Sealer {
    /// `chain` sealed as `seal_log` seals it.
    ///
    /// # Errors
    /// As `seal_log`.
    pub async fn seal_log(&self, chain: Chain, store: &mut impl HeadWriter) -> Result<Outcome, Refusal> {
        seal_log(&self.key, chain, store).await
    }
}

/// Sign every block of `chain` the store holds no head for, in order, and write each head to `store`. The store's latest
/// head is checked against the key's public key first, and the chain against that head: a chain whose last block is
/// below it (a tail cut), or that differs from it, or that does not hold together, is withheld.
///
/// # Errors
/// `HeadSignatureRefused` when the store's latest head is not signed by the key; the store's refusal of a write;
/// the seal's refusal from a hash.
pub async fn seal_log(key: &SigningKey, chain: Chain, store: &mut impl HeadWriter) -> Result<Outcome, Refusal> {
    let publication = store.latest(chain.wall()).await?.publication(&key.verifying_key())?;
    match chain.intact(&publication)? {
        Verdict::Tampered(report) => Ok(Outcome::Withheld(report)),
        Verdict::Intact(intact) => {
            let mut written = 0_usize;
            let unsigned = intact.blocks().values().filter(|block| match &publication {
                Publication::Nothing => true,
                Publication::Latest(head) => block.sequence() > head.sequence(),
            });
            for block in unsigned {
                store.write_head(sign(key, &Head::of(block))?).await?;
                written = written.checked_add(1).ok_or(Refusal::CountBeyondRange)?;
            }
            Ok(Outcome::Signed(written))
        }
    }
}
