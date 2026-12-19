//! Which commits' rows a verify compared.

/// Which commits' rows a verify compared: none, when it read the chain alone (`verify_chain`), or this many.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Compared {
    /// The chain alone was read; no commit's rows were compared.
    ChainOnly,
    /// The rows of this many commits were compared.
    Commits(usize),
}
