//! What a signed body that is no command is refused with (ADR 0004, ADR 0005 section 5): the codes and their words alone, so every
//! module that passes one up names no parse of a body.

use crate::words::Words;

/// Why a body is no command before any check of the engine's own runs: its bytes are not JSON, or the JSON is not the body's shape.
/// One variant and one code per cause, JG1700 to JG1709.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refusal {
    /// The bytes are not JSON: they end early or break the syntax.
    NotJson,
    /// The JSON is not the body's shape: a field is missing, unknown or of another type, or a name is not one of the names its place takes.
    ShapeWrong,
    /// The body declares a fact, a measure or a kind and also starts, changes, moves, joins, begins or calls: an act that declares does
    /// nothing else (JG064).
    DeclaresAndActs,
    /// A start names a link its kind does not declare (founder-rulings.md#place, 2026-12-01).
    LinkFieldUnknown,
    /// A start names one link twice.
    LinkFieldRepeated,
    /// A start of a kind with a required link names no unit for it.
    LinkRequiredMissing,
    /// A start names a link whose declaration names no state for the node it begins.
    LinkStateUnnamed,
    /// An erasure names no fact (ADR 0012 step 2): an erasure destroys the keys of the facts it names, so one that names none is no erasure.
    ErasureNamesNoFact,
    /// An erasure carries no developer confirmation: an erase is a dangerous operation and its act must carry the confirmations
    /// the developer gave for it (founder, 2026-12-29: "erase must occur as a dangerous operation and must fill up some checkboxes").
    EraseConfirmationsMissing,
}

base::coded! {
    Refusal passes []
    NotJson = base::Code::ActBodyNotJson,
    ShapeWrong = base::Code::ActBodyShapeWrong,
    DeclaresAndActs = base::Code::DeclaresAndActs,
    LinkFieldUnknown = base::Code::LinkFieldUnknown,
    LinkFieldRepeated = base::Code::LinkFieldRepeated,
    LinkRequiredMissing = base::Code::LinkRequiredMissing,
    LinkStateUnnamed = base::Code::LinkStateUnnamed,
    ErasureNamesNoFact = base::Code::ErasureNamesNoFact,
    EraseConfirmationsMissing = base::Code::EraseConfirmationsMissing,
}

impl Refusal {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> Words {
        match self {
            Self::NotJson => Words::new("The act's body is not JSON: it ends early or breaks the syntax.", "Send the body as one complete JSON object, signed exactly as sent."),
            Self::ShapeWrong => Words::new("The act's body is JSON but not the body's shape: a field is missing, unknown or of another type.", "Name every part the contract shows, each list present even when empty, and nothing else."),
            Self::DeclaresAndActs => Words::new("The body declares something and also starts, changes, moves, joins, begins or calls.", "Send the declaration as an act of its own, then the act that uses it."),
            Self::LinkFieldUnknown => Words::new("A start names a link its kind does not declare.", "Name only the links the kind declares."),
            Self::LinkFieldRepeated => Words::new("A start names one link twice.", "Name each link once."),
            Self::LinkRequiredMissing => Words::new("A start of a kind with a required link names no unit for it.", "Name a unit for every required link of the kind."),
            Self::LinkStateUnnamed => Words::new("A start names a link whose declaration names no state for the node it begins.", "Declare the link with the node state it begins in."),
            Self::ErasureNamesNoFact => Words::new("An erasure names no fact.", "Name at least one sensitive fact of the unit to erase."),
            Self::EraseConfirmationsMissing => Words::new("An erasure carries no developer confirmation.", "State the developer's confirmations for the erasure in the act's erasure."),
        }
    }

    /// The refusal a JSON parser's error is: syntax and early end are not JSON, a wrong shape of data is the body's shape.
    pub(super) fn of(error: &serde_json::Error) -> Self {
        match error.classify() {
            serde_json::error::Category::Io | serde_json::error::Category::Syntax | serde_json::error::Category::Eof => Self::NotJson,
            serde_json::error::Category::Data => Self::ShapeWrong,
        }
    }
}
