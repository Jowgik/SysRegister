//! What the deploy route answers.

use super::step::StepAnswer;
use contract::wire::Kind;
use contract::wire_types;

wire_types! {
    /// An act the deploy applied.
    AppliedAnswer {
        wall: String => Kind::Id,
        transaction: String => Kind::Id,
    }

    /// The act the engine refused and why: its code, its transaction and, for a move, every unit and node that breaks the version.
    RefusedAnswer {
        wall: String => Kind::Id,
        code: String => Kind::Text("the refusal's code"),
        transaction: String => Kind::Id,
        units: Vec<String> => Kind::IdList("a unit or node of the wall that breaks the version moved to, in the order of their ids"),
    }

    /// `POST /v1/walls/{wall}/deploy`: what the call applied, what it was refused, and what is left.
    DeployAnswer {
        project: String => Kind::Id,
        wall: String => Kind::Id,
        environment: String => Kind::Text("the environment moved: sandbox or production"),
        applied: Vec<AppliedAnswer> => Kind::List(AppliedAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        refused: Option<RefusedAnswer> => Kind::Optional(RefusedAnswer::schema),
        sealing: Vec<String> => Kind::TextList("a kind whose declaring act is not yet signed: ask again shortly"),
        next: Vec<StepAnswer> => Kind::List(StepAnswer::schema),
        done: bool => Kind::Flag("true when the wall holds the file's version of every kind and nothing is left to sign"),
    }
}

impl DeployAnswer {
    /// The acts this call applied, in order.
    #[must_use]
    pub fn applied(&self) -> &[AppliedAnswer] {
        &self.applied
    }

    /// The act the engine refused, when it refused one.
    #[must_use]
    pub const fn refused(&self) -> Option<&RefusedAnswer> {
        self.refused.as_ref()
    }

    /// The kinds whose declaring act the sealer has not signed yet.
    #[must_use]
    pub fn sealing(&self) -> &[String] {
        &self.sealing
    }

    /// The acts left to sign.
    #[must_use]
    pub fn next(&self) -> &[StepAnswer] {
        &self.next
    }

    /// Whether the wall holds the file's version of every kind.
    #[must_use]
    pub const fn done(&self) -> bool {
        self.done
    }
}

impl RefusedAnswer {
    /// The engine's code of the refusal.
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// Every unit and node that breaks the version, as ids.
    #[must_use]
    pub fn units(&self) -> &[String] {
        &self.units
    }
}
