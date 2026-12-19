//! Who a signed read is.

use crate::refusal::Refusal;
use crate::walls::door::Walls;
use crate::writer::Writer;
use trigger::refusal::Refusal as TriggerRefusal;

impl Walls {
    /// Who the signed read `received` is, at `at` (microseconds), by the keys the wall's own rows hold: the service role when one of
    /// them signed it, a reader given the sealed bytes when the proof names a key the wall does not hold (the portal's granted key
    /// among them). It is the one maker of a `ServiceRole`.
    ///
    /// # Errors
    /// The database's refusal; `RowTagFailed` when a key row fails its tag; the refusal of a key the wall holds but the proof does
    /// not meet (`KeyEnded`, `KeyNotYetValid`, `KeyOfAnotherOrigin`, `AgentOfAnotherKey`, `ProofDoesNotMatch`).
    pub async fn reader(&self, by: &Writer, received: &trigger::claim::Received, at: i64) -> Result<crate::opening::Reader, Refusal> {
        let mut work = self.begin(by).await?;
        let rows = work.origin_rows().await;
        let (begun, ended) = work.ended(rows).await?;
        let keys = trigger::key::KeySet::of(by.wall(), &begun, &ended)?;
        match received.clone().verify(&keys, at, base::fact::Facts::None) {
            Ok(_proven) => Ok(crate::opening::Reader::Service(crate::opening::ServiceRole::of(by.wall(), received.proof().key()))),
            Err(TriggerRefusal::KeyUnknown) => Ok(crate::opening::Reader::Ungranted),
            Err(refused) => Err(Refusal::from(refused)),
        }
    }
}
