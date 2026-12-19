//! What verifying found wrong.

use super::run::Run;
use crate::table::Table;
use base::id::Uuid;

/// What verifying found wrong, and where.
/// A finding names the refusal a unit gave for a row as `R`, the refusal the engine fixes (its one closed enum of every
/// refusal), so no text and no type outside that enum names one.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Finding<R> {
    /// A table of a commit has the block's count of rows but another root: a row of it changed.
    RowChanged {
        /// The commit.
        commit: i64,
        /// The table.
        table: Table,
    },
    /// A table of a commit has fewer rows than its block counts, or none at all: a row was removed.
    RowRemoved {
        /// The commit.
        commit: i64,
        /// The table.
        table: Table,
    },
    /// A table of a commit has more rows than its block counts, or its block holds no such table: a row was added.
    RowAdded {
        /// The commit.
        commit: i64,
        /// The table.
        table: Table,
    },
    /// A block does not hold together: its head, its wall, its place in the numbering or its link.
    BlockChanged {
        /// The block's number.
        sequence: i64,
    },
    /// Blocks `from` to `to` are missing, and the block after them does not follow the block before them.
    BlockRemoved {
        /// The first missing number.
        from: i64,
        /// The last missing number.
        to: i64,
    },
    /// Numbers `from` to `to` are missing, and the block after them does follow the block before them.
    SequenceGap {
        /// The first missing number.
        from: i64,
        /// The last missing number.
        to: i64,
    },
    /// Blocks `from` to `to`, the last published, are missing from the end: the published head is not reached.
    TailRemoved {
        /// The first missing number.
        from: i64,
        /// The published number.
        to: i64,
    },
    /// Rows of a commit that no block seals and no removal explains.
    CommitNotSealed {
        /// The commit.
        commit: i64,
    },
    /// Rows of a transaction that no block names: it has no commit number the verifier can prove.
    TransactionNotSealed {
        /// The transaction.
        transaction: Uuid,
    },
    /// A repeat row that no block names: it has no commit number the verifier can prove.
    RepeatNotSealed {
        /// The repeat's trigger.
        trigger: Uuid,
    },
    /// A row of a commit's table whose fields its unit refuses, so it gives no leaf: the refusal.
    RowRefused {
        /// The commit.
        commit: i64,
        /// The table.
        table: Table,
        /// The unit's refusal.
        refusal: R,
    },
    /// A row of a commit's table that follows a row that was removed, so its fields give no leaf the verifier can prove.
    RowUnverifiable {
        /// The commit.
        commit: i64,
        /// The table.
        table: Table,
    },
    /// A membership row of a commit breaks the run of numbers its (node, member) or its node holds across the commits before it.
    MembershipRunBroken {
        /// The commit.
        commit: i64,
        /// The run.
        run: Run,
    },
    /// A row of a table that no commit reaches: the key it carries (a transaction, a trigger, an action, a node, or the unit of a
    /// fact or a holding no version of its transaction made) is the key of nothing the seal covers, so no block counts it. The
    /// verifier names the row by its table and that key; a row whose key cannot be read has the nil id.
    RowOrphaned {
        /// The table.
        table: Table,
        /// The key the row carries that no commit has.
        key: Uuid,
    },
    /// A row whose key column its unit cannot read, so no commit can be found for it: named by its table, the unit's refusal of
    /// the row and its refusal of the key cell, never by an id the verifier would have to make up.
    RowKeyUnreadable {
        /// The table.
        table: Table,
        /// The unit's refusal of the row.
        refusal: R,
        /// The unit's refusal of the row's key cell.
        key: R,
    },
    /// The path the wall's root took in a commit, as stored, is not the path the units' hashes give: a path row changed,
    /// was removed or was added.
    WallPathChanged {
        /// The commit.
        commit: i64,
    },
    /// A path node of the wall's root stored under a transaction the wall does not hold: no commit of the wall made it (a node
    /// copied from another wall, or put under an id of no transaction).
    WallPathOrphaned {
        /// The transaction the node is stored under.
        transaction: Uuid,
    },
    /// A path node of the wall's root its unit cannot read: it is left out of its commit's path, which is then named changed
    /// (`WallPathChanged`), and is named here by the unit's refusal of the row, whole.
    WallPathUnreadable {
        /// The unit's refusal of the row.
        refusal: R,
    },
    /// The wall's root after a commit, as the units' hashes give it, is not the root its block holds (design.md 4.6): a unit's
    /// version was changed, removed or added, or the block's root is not the wall's.
    WallRootChanged {
        /// The commit.
        commit: i64,
    },
}
