//! Who a read is of.

use base::id::Uuid;

/// Who a read is of, which decides where its scope comes from. It opens no sealed value: a sensitive fact is opened to the wall's own
/// keys alone (`opening::Reader`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadBy {
    /// An agent of the wall: its read grants there decide.
    Agent(Uuid),
    /// Jowgik's own portal, which reads every fact of a developer's wall and acts on none (founder-rulings.md#identity-agent-permission,
    /// 2026-11-26, "supabase way."). It is no agent of the wall, so no grant of the wall names it.
    Platform,
}
