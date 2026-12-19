//! Where a finding starts.

use super::finding::Finding;

/// Where a finding starts: at a commit, or nowhere in the chain. Commits order before the unplaced, by number.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum At {
    /// At this commit number.
    Commit(i64),
    /// At a transaction no block names.
    Unplaced,
}

impl<R> Finding<R> {
    /// The commit number the finding starts at, or `Unplaced` for a transaction no block names.
    #[must_use]
    pub const fn at(&self) -> At {
        match self {
            Self::RowChanged { commit, .. }
            | Self::RowRemoved { commit, .. }
            | Self::RowAdded { commit, .. }
            | Self::RowRefused { commit, .. }
            | Self::RowUnverifiable { commit, .. }
            | Self::MembershipRunBroken { commit, .. }
            | Self::WallPathChanged { commit }
            | Self::WallRootChanged { commit }
            | Self::CommitNotSealed { commit } => At::Commit(*commit),
            Self::BlockChanged { sequence } => At::Commit(*sequence),
            Self::BlockRemoved { from, .. } | Self::SequenceGap { from, .. } | Self::TailRemoved { from, .. } => At::Commit(*from),
            Self::TransactionNotSealed { .. }
            | Self::RepeatNotSealed { .. }
            | Self::RowOrphaned { .. }
            | Self::RowKeyUnreadable { .. }
            | Self::WallPathOrphaned { .. }
            | Self::WallPathUnreadable { .. } => At::Unplaced,
        }
    }
}
