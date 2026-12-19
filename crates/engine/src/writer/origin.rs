//! Keeps the origin keys the wall's commands are proven under.

use super::applying::Applying;
use std::sync::Arc;
use trigger::key::KeySet;

impl Applying {
    /// The origin keys `keys` but those held out: a key a failing act began or ended proves nothing until it is restored.
    fn standing(&self, keys: KeySet) -> KeySet {
        keys.without(|id| self.held.contains_key(&id))
    }

    /// The wall's origin keys now: those `keys` holds but the keys held out, the ones the writer proves under and the ones its callers
    /// check the signature of their commands against, in their own tasks.
    pub(super) fn keep_origin(&mut self, keys: KeySet) {
        let standing = Arc::new(self.standing(keys));
        self.origin = Arc::clone(&standing);
        let _earlier = self.published.send_replace(standing);
    }
}
