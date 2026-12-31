//! An update of a wall's kinds as every route shows it (design.md 4.7: "Every update ... carries its tag from one closed set and a stated
//! reason, both recorded with its act and shown with it"): declared once here, for the deploys list, the acts list and a kind's versions.

use crate::wire::Kind;
use crate::wire_types;
use engine::kind_rules::carried::Restores;
use engine::kind_rules::updates::{Changes, Update, Updated};

wire_types! {
    /// One update of a wall's kinds an act makes, or asked when it was refused: its tag, its kind, what it changes and why.
    UpdateAnswer {
        tag: String => Kind::Text("declared, moved, data_step (a move whose act brings units to the version), deprecated, end_moved, retired, kept (put back in force) or rollback"),
        kind: String => Kind::Text("the name of the kind updated"),
        #[serde(skip_serializing_if = "Option::is_none")]
        version: Option<i64> => Kind::OptionalInteger("the version declared or moved to; left out for a step of a kind's end"),
        #[serde(skip_serializing_if = "Option::is_none")]
        restores: Option<i64> => Kind::OptionalInteger("the earlier version whose body a rollback's version restores; left out for any other update"),
        #[serde(skip_serializing_if = "Option::is_none")]
        ends: Option<i64> => Kind::OptionalInteger("microseconds, the end a moved end states, or when a retired kind retired; left out for any other update"),
        reason: Option<String> => Kind::OptionalText("why the update is made, as its act states it; null when the deploy that made it stated no reason"),
    }
}

impl UpdateAnswer {
    /// `update` as the routes show it.
    #[must_use]
    pub fn of(update: &Update) -> Self {
        let (version, restores, ends) = match update.changes() {
            Changes::Version(version, Restores::Version(restored)) => (Some(*version), Some(*restored), None),
            Changes::Version(version, Restores::Nothing) => (Some(*version), None, None),
            Changes::End(ends) => (None, None, *ends),
        };
        Self { tag: String::from(update.tag().word()), kind: String::from(update.kind()), version, restores, ends, reason: update.reason().words().map(String::from) }
    }

    /// The update of `act` that brings the version `version` of the kind named `kind`, none when it brings no such version. An
    /// act carries one version at most, and that update is its first (`Updated::Read`).
    #[must_use]
    pub fn of_version(act: &Updated, kind: &str, version: i64) -> Option<Self> {
        Self::each(act).into_iter().next().filter(|update| update.kind == kind && update.version == Some(version))
    }

    /// Every update of `act`, in order; none when what the act states does not read back, which the code it was refused with tells.
    #[must_use]
    pub fn each(act: &Updated) -> Vec<Self> {
        match act {
            Updated::Read(updates) => updates.iter().map(Self::of).collect(),
            Updated::Unread(_refusal) => Vec::new(),
        }
    }
}
