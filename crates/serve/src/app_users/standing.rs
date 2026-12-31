//! Whether an usher's key stands on its wall.

use super::usher::Usher;
use crate::{Front, Opened};
use contract::refusal::Refusal;
use trigger::key::{KeyEnd, KeyNamed};

impl Front {
    /// Whether the wall `opened` holds the usher's key under the usher's own ids and public bytes, begun by the wall's own act and not ended.
    /// A key another agent began under the same id is not the usher's.
    ///
    /// # Errors
    /// The refusals of reading the wall's keys.
    pub(super) async fn stands(&self, opened: &Opened, usher: &Usher) -> Result<bool, Refusal> {
        let held = self.wall_keys(opened).await?;
        let key = usher.ids.named(&KeyNamed::Id);
        if !held.holds(key) {
            return Ok(false);
        }
        let named = held.named(key)?;
        Ok(match named.validity().end() {
            KeyEnd::Open => named.bytes() == usher.public()? && named.agent() == usher.ids.named(&KeyNamed::Agent),
            KeyEnd::Ended(_at) => false,
        })
    }
}
