//! The names the triggers table is written with.

use crate::stored::shared;
use sea_query::Iden;

/// The table of triggers and its columns: an enum, so no column is named by loose text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Column {
    /// The table itself.
    Table,
    /// The wall the trigger belongs to.
    Wall,
    /// The trigger's id.
    Id,
    /// The origin whose key signed it.
    Origin,
    /// The agent it names.
    Agent,
    /// The action it names.
    Action,
    /// The hash of what it asks.
    Payload,
    /// The system time the trigger was proven at.
    Time,
    /// The custom key, absent when the trigger has none.
    CustomKey,
    /// The key that made the proof, absent where a kind caused the trigger.
    ProofKey,
    /// The proof, absent where a kind caused the trigger.
    Proof,
    /// The name of the kind that caused the trigger, absent where a key signed it.
    CausedKind,
    /// The version of that kind.
    CausedVersion,
    /// The due time by which the kind caused the trigger, absent unless it was a time.
    CausedTime,
    /// The transaction of the act by which the kind caused the trigger, as text, absent unless it was an act.
    CausedAct,
    /// The node a due time was on, by which the kind caused the trigger, as text, absent unless it was a due time on a node.
    CausedNode,
    /// The trigger's leaf.
    Leaf,
    /// The transaction that wrote the trigger: its act's, applied or refused.
    Transaction,
    /// The name of the kind the trigger is realized under (not the kind that caused it: `CausedKind`).
    Kind,
    /// The version of that kind.
    KindVersion,
    /// The case of the source, by its number (`SourceCase`): signed, or caused by which case of `By`.
    SourceCase,
}

impl Iden for Column {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::Triggers.name(),
            Self::Wall => shared::WALL,
            Self::Id => "id",
            Self::Origin => "origin_id",
            Self::Agent => "agent_id",
            Self::Action => "action_id",
            Self::Payload => "payload_hash",
            Self::Time => "at",
            Self::CustomKey => "custom_key",
            Self::ProofKey => "proof_key_id",
            Self::Proof => "proof",
            Self::CausedKind => "cause_name",
            Self::CausedVersion => "cause_version",
            Self::CausedTime => "cause_time",
            Self::CausedAct => "cause_act",
            Self::CausedNode => "cause_node",
            Self::Leaf => shared::LEAF,
            Self::Transaction => shared::TX,
            Self::Kind => "kind",
            Self::KindVersion => "kind_version",
            Self::SourceCase => "source_case",
        }
    }
}

/// The names of the table's keys, indexes and checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constraint {
    /// A trigger within its wall.
    Key,
    /// One custom key per origin.
    CustomKeyOncePerOrigin,
    /// A custom key is 1 to 255 characters.
    CustomKeyLength,
    /// One ask once under a custom key of an origin.
    AskOnce,
    /// A trigger holds a proof or a cause, never both and never neither: a cause is a kind, its version and a time, a time on a node,
    /// or an act.
    SourceOne,
}

impl Iden for Constraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "triggers_key",
            Self::CustomKeyOncePerOrigin => "triggers_custom_key_once_per_origin",
            Self::CustomKeyLength => "triggers_custom_key_length",
            Self::AskOnce => "triggers_ask_once",
            Self::SourceOne => "triggers_source_one",
        }
    }
}
