//! What a claim's action does to keys.

use action::operation::Operation;
use base::id::Uuid;
use contract::refusal::Refusal;

/// What a claim's action does to keys: begins or ends one, or neither.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyAct {
    /// A key's beginning or end.
    Keys,
    /// Any other act.
    Other,
}

impl KeyAct {
    /// What `action` does to keys: the writer holds the action to the operation the command calls (`ActionNotOperation`), so a key
    /// act cannot travel under another action.
    pub(crate) fn of(action: Uuid) -> Result<Self, Refusal> {
        if action == Operation::BeginKey.action()? || action == Operation::EndKey.action()? { Ok(Self::Keys) } else { Ok(Self::Other) }
    }
}
