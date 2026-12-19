//! Whether a Join names the node it begins.

/// Whether a Join names the node it begins, so that a later step can name it (a Leave): a case of the step, never an absent name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum NodeName {
    /// The node is not named: no later step names it.
    Unnamed,
    /// The node is named so.
    Named(String),
}
