//! Is a trigger kind as the file writes it.

use serde::Deserialize;

/// One fact of a trigger kind as the file writes it: the name of a fact the project declares, and whether it is personal data.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TriggerFactFile {
    pub(super) name: String,
    pub(super) sensitive: bool,
}

/// When a unit of a scheduled kind is due, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum DueFile {
    /// The kind's own: first due at `first`, again each `period`, both in microseconds.
    Period { first: i64, period: i64 },
    /// The time each unit states as its fact of this name.
    Fact { name: String },
}

/// One parameter of the called operation and the fact of the followed kind that supplies it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceFile {
    pub(super) parameter: String,
    pub(super) fact: String,
}

/// What each firing calls, as the file writes it: an Operation kind by name, the fact the act states on the unit, the parameter whose
/// argument it states there, and one source per parameter.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallFile {
    pub(super) operation: String,
    pub(super) target: String,
    pub(super) stated: String,
    pub(super) sources: Vec<SourceFile>,
}

/// Where a trigger of the kind comes from, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum OriginFile {
    /// A key signs the trigger. Written with braces, because serde reads a unit case of a tagged enum past any field beside its tag,
    /// whatever `deny_unknown_fields` says.
    Signed {},
    /// The writer starts it for each unit of the kind `follows` whose due time has come.
    Scheduled { follows: String, due: DueFile, calls: CallFile },
    /// The writer starts it after an applied act changed a unit of the kind `follows`.
    Reacting { follows: String, calls: CallFile },
}

/// A trigger kind as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TriggerFile {
    pub(super) name: String,
    pub(super) origin: OriginFile,
    pub(super) facts: Vec<TriggerFactFile>,
}

impl TriggerFile {
    /// The kind's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The origin as the file writes it.
    #[must_use]
    pub const fn origin(&self) -> &OriginFile {
        &self.origin
    }
}
