//! The names of the keys and checks of the four tables.

use sea_query::Iden;

/// The names of the keys and checks of the four tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constraint {
    /// A node within its wall.
    Key,
    /// A version once for its node.
    VersionKey,
    /// A version's node exists.
    VersionNode,
    /// A version and its leaf, the key the current row names.
    VersionHead,
    /// A version starts at 1.
    VersionFromOne,
    /// A fact once for each attribute of a version.
    FactKey,
    /// A fact's version exists.
    FactVersion,
    /// A current row once for each node.
    CurrentKey,
    /// A current row names a version of its node with that version's leaf.
    CurrentVersion,
}

impl Iden for Constraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "nodes_key",
            Self::VersionKey => "node_versions_key",
            Self::VersionNode => "node_versions_node",
            Self::VersionHead => "node_versions_head",
            Self::VersionFromOne => "node_versions_version_from_one",
            Self::FactKey => "node_facts_key",
            Self::FactVersion => "node_facts_version",
            Self::CurrentKey => "node_current_key",
            Self::CurrentVersion => "node_current_version",
        }
    }
}
