//! Says who signs the act a plan describes.

use base::id::Uuid;

/// Who signs the act a plan describes: an agent, or no one, for a plan built with no trigger (a test's), whose rules that ask for
/// the agent are refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Signed {
    /// The agent that signs the act.
    By(Uuid),
    /// No agent signs it.
    Nobody,
}
