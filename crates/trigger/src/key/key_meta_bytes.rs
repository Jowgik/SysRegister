//! A key's metadata as the bytes of a command's key change.

use super::key_meta::KeyMeta;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};

/// A key's metadata in a stored command: who ordered it, its name, its reason, its tag and its role, each text with its count.
impl Part for KeyMeta {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.id(self.ordered_by());
        put.text(self.name());
        put.text(self.reason());
        put.text(self.tag().word());
        put.text(self.role().word());
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let ordered_by = take.id()?;
        let (name, reason, tag, role) = (take.text()?, take.text()?, take.text()?, take.text()?);
        Self::restored(ordered_by, name, reason, tag, role)
    }
}
