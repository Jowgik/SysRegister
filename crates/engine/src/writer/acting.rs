//! The acting key's metadata as the writer holds it for one act.

use crate::memory::Memory;
use crate::refusal::Refusal;
use trigger::Proven;
use trigger::key::KeyMeta;
use trigger::source::Source;

/// The metadata of the key whose proof signed `trigger`, read from the writer's memory, none for a caused trigger (which no key
/// signs) or a key begun before keys carried metadata. The acting agent's identity is its key's: name, reason, tag and role.
///
/// # Errors
/// The trigger unit's refusal when the wall's key rows do not fold to a key set.
pub(super) fn acting_meta(trigger: &Proven, memory: &Memory) -> Result<Option<KeyMeta>, Refusal> {
    match trigger.source() {
        Source::Signed(proof) => {
            let keys = memory.origin_keys(trigger.wall())?;
            let held = keys.named(proof.key())?;
            Ok(held.meta().cloned())
        }
        Source::Caused(_caused) => Ok(None),
    }
}
