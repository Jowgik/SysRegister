//! The names the memberships table is written with.

use crate::stored::shared;
use ::node::member::Atom;
use sea_query::Iden;

/// The membership changes table and its columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Column {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The transaction that made the change.
    Transaction,
    /// The change's line in its transaction, from 1.
    Line,
    /// The node.
    Node,
    /// The member, in the column of its atom: its id where the member is of that atom, absent in the other four.
    Reference(Atom),
    /// Whether the change joins (true) or leaves (false).
    Step,
    /// The change's sequence among the changes of its (node, member), from 1.
    Sequence,
    /// The change's place among the changes of its node, from 1.
    Place,
    /// The node's count after the change.
    CountAfter,
    /// The change's leaf.
    Leaf,
}

impl Iden for Column {
    fn unquoted(&self) -> &str {
        match self {
            Self::Reference(Atom::Record) => "record_ref",
            Self::Reference(Atom::Trigger) => "trigger_ref",
            Self::Reference(Atom::Action) => "action_ref",
            Self::Reference(Atom::Transaction) => "transaction_ref",
            Self::Reference(Atom::Node) => "node_ref",
            Self::Table => crate::table::Table::Memberships.name(),
            Self::Wall => shared::WALL,
            Self::Transaction => "transaction_id",
            Self::Line => shared::LINE,
            Self::Node => "node_id",
            Self::Step => "joined",
            Self::Sequence => "sequence",
            Self::Place => "place",
            Self::CountAfter => "count_after",
            Self::Leaf => shared::LEAF,
        }
    }
}

/// The names of the table's keys and checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constraint {
    /// A line within its transaction.
    Key,
    /// A place within its node.
    Placed,
    /// A sequence within its (node, member), for each atom.
    Sequenced(Atom),
    /// A (node, member) once in a transaction, for each atom.
    Once(Atom),
    /// The change's transaction exists.
    Transaction,
    /// The change's node exists.
    Node,
    /// The change's member exists in the table of its atom.
    Member(Atom),
    /// Exactly one member column is set.
    OneMember,
    /// Lines start at 1.
    LineFromOne,
    /// Sequences start at 1.
    SequenceFromOne,
    /// Places start at 1.
    PlaceFromOne,
    /// A count is never below nothing.
    CountNotBelowZero,
}

impl Iden for Constraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "memberships_key",
            Self::Placed => "memberships_placed",
            Self::Sequenced(Atom::Record) => "memberships_sequenced_record",
            Self::Sequenced(Atom::Trigger) => "memberships_sequenced_trigger",
            Self::Sequenced(Atom::Action) => "memberships_sequenced_action",
            Self::Sequenced(Atom::Transaction) => "memberships_sequenced_transaction",
            Self::Sequenced(Atom::Node) => "memberships_sequenced_node",
            Self::Once(Atom::Record) => "memberships_once_record",
            Self::Once(Atom::Trigger) => "memberships_once_trigger",
            Self::Once(Atom::Action) => "memberships_once_action",
            Self::Once(Atom::Transaction) => "memberships_once_transaction",
            Self::Once(Atom::Node) => "memberships_once_node",
            Self::Transaction => "memberships_transaction",
            Self::Node => "memberships_node",
            Self::Member(Atom::Record) => "memberships_member_record",
            Self::Member(Atom::Trigger) => "memberships_member_trigger",
            Self::Member(Atom::Action) => "memberships_member_action",
            Self::Member(Atom::Transaction) => "memberships_member_transaction",
            Self::Member(Atom::Node) => "memberships_member_node",
            Self::OneMember => "memberships_one_member",
            Self::LineFromOne => "memberships_line_from_one",
            Self::SequenceFromOne => "memberships_sequence_from_one",
            Self::PlaceFromOne => "memberships_place_from_one",
            Self::CountNotBelowZero => "memberships_count_not_below_zero",
        }
    }
}
