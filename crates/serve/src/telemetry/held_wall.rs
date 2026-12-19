//! The wall a refused proof is counted on.

use crate::Front;
use base::id::Uuid;

impl Front {
    /// The wall `wall` when the front holds it, open or refused at its open; none for a wall it does not hold, so a refused proof
    /// naming a made-up wall is counted under none.
    pub(crate) async fn held(&self, wall: Option<Uuid>) -> Option<Uuid> {
        let named = wall?;
        self.opened.lock().await.contains_key(&named).then_some(named)
    }
}
