//! How the seal reads the holding rows a commit stored.

/// How the seal reads the holding rows a commit stored: each held to the holdings its paths make, or left unnamed because the audit
/// makes every holding again from the paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HoldingCheck {
    /// A stored holding row that is not the one the paths make is named.
    Stored,
    /// The holdings are made again from the paths, so no stored holding row is named.
    Rebuilt,
}
