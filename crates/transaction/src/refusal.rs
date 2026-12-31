//! Every refusal the transaction unit gives: one variant and one code per cause (JG500 to JG599), and the refusals of
//! the units below passed up as they are, each with its own code. A refusal is a value, never a panic and never a string
//! (founder-rulings.md#no-sql-and-strict-code).

use record::refusal::Refusal as RecordRefusal;
use base::refusal::Refusal as UnitRefusal;
use base::words::{Said, Words};

/// Why the transaction unit refused.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refusal {
    /// The abstract unit refused: an id, a time or a leaf.
    Unit(UnitRefusal),
    /// The record unit refused: an amount or a line number, which it owns.
    Record(RecordRefusal),
    /// A reason is empty or no character of it shows (`base::blank`).
    ReasonBlank,
    /// Path rows are stored under a refused transaction: it moves nothing.
    RefusedMovesValue,
    /// The paths' lines are not 1, 2, 3 and on, each once.
    LineOutOfOrder,
    /// A transaction names another wall or trigger than the trigger it is checked against.
    TriggerDisagrees,
    /// A stored transaction's leaf is not the leaf of its fields and paths.
    LeafMismatch,
    /// A path leaves or reaches a unit that has no start in its wall (connected).
    PathUnitUnknown,
    /// A transaction changes nothing: no value moves, no fact changes, no unit starts (rule 1, "A transaction exists only
    /// when something changes").
    ChangesNothing,
    /// A stored number names no refusal's code.
    CauseNumberUnknown,
    /// A transaction states two facts of one attribute: a transaction holds one value per attribute.
    FactAttributeRepeated,
    /// An act moves value by more paths than one act may (`ceiling::PATHS`, Decided 2026-11-15d, 1).
    PathsOverCeiling,
    /// An act states more facts than one act may (`ceiling::FACTS`, Decided 2026-11-15d, 1).
    FactsOverCeiling,
    /// An act asks more memberships than one act may (`ceiling::MEMBERSHIPS`, Decided 2026-11-15d, 1).
    MembershipsOverCeiling,
    /// An act begins more units than one act may (`ceiling::STARTS`, Decided 2026-11-15e, 2).
    StartsOverCeiling,
}

base::coded! {
    Refusal passes [Unit = 1, Record = 2]
    ReasonBlank = base::Code::ReasonBlank,
    RefusedMovesValue = base::Code::RefusedMovesValue,
    LineOutOfOrder = base::Code::LineOutOfOrder,
    TriggerDisagrees = base::Code::TriggerDisagrees,
    LeafMismatch = base::Code::TransactionLeafMismatch,
    PathUnitUnknown = base::Code::PathUnitUnknown,
    ChangesNothing = base::Code::TransactionChangesNothing,
    // JG503, the paths of a measure not summing to zero, is retired: a path lowers one holding and raises another by one amount,
    // so every measure balances by construction (design.md, section 5) and no path is refused for not balancing.
    // JG510, a text naming no refusal's code, is retired with the reading of a cause from its text (Decided 2026-11-14d):
    // a cause is read back by its number only, never by matching its text.
    // JG513, JG514 and JG515 are retired (a stored outcome is the presence of its refusal's number) and never reused.
    FactAttributeRepeated = base::Code::TransactionFactAttributeRepeated,
    CauseNumberUnknown = base::Code::CauseNumberUnknown,
    // JG518, a reason holding a NUL byte, is retired: the abstract unit's TextHoldsNul is that refusal, under its own code.
    PathsOverCeiling = base::Code::PathsOverCeiling,
    FactsOverCeiling = base::Code::FactsOverCeiling,
    MembershipsOverCeiling = base::Code::MembershipsOverCeiling,
    StartsOverCeiling = base::Code::StartsOverCeiling,
}

impl Refusal {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::Unit(passed) => passed.words(),
            Self::Record(passed) => passed.words(),
            Self::ReasonBlank => Said::Own(Words::new("A transaction's reason is empty or has no visible character.", "Write a reason for the transaction.")),
            Self::RefusedMovesValue => Said::Own(Words::new("A refused transaction moves value; a refused act moves nothing.", "Send a valid transaction; a refused one changes nothing.")),
            Self::LineOutOfOrder => Said::Own(Words::new("The paths' lines are not numbered 1, 2, 3 and on, each once.", "Number the paths' lines in order from 1.")),
            Self::TriggerDisagrees => Said::Own(Words::new("A transaction names another organization or trigger than the trigger it is checked against.", "Send the transaction under its own trigger and organization.")),
            Self::LeafMismatch => Said::Own(Words::new("A stored transaction does not match its fields and paths.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::PathUnitUnknown => Said::Own(Words::new("A path leaves or reaches a unit that has no start in its organization.", "Start the unit first, or check the unit ids in the path.")),
            Self::ChangesNothing => Said::Own(Words::new("A transaction changes nothing: no value moves, no fact changes, no unit starts.", "Give the transaction at least one change.")),
            Self::FactAttributeRepeated => Said::Own(Words::new("A transaction states two facts of one attribute.", "State one value per attribute in a transaction.")),
            Self::CauseNumberUnknown => Said::Own(Words::new("A stored number names no refusal code.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::PathsOverCeiling => Said::Own(Words::new("An act moves value by more paths than one act may hold.", "Split the changes into several acts.")),
            Self::FactsOverCeiling => Said::Own(Words::new("An act states more facts than one act may hold.", "Split the changes into several acts.")),
            Self::MembershipsOverCeiling => Said::Own(Words::new("An act asks for more membership changes than one act may hold.", "Split the changes into several acts.")),
            Self::StartsOverCeiling => Said::Own(Words::new("An act begins more units than one act may hold.", "Split the changes into several acts.")),
        }
    }
}

impl From<UnitRefusal> for Refusal {
    fn from(passed: UnitRefusal) -> Self {
        Self::Unit(passed)
    }
}

/// A record refusal passed up keeps the unit that owns its code: one the record itself passed up from the abstract unit (an
/// amount out of range, a time before 1970) is the abstract unit's, as `Unit`, never `Record(Unit(..))`, so one cause has
/// one form.
impl From<RecordRefusal> for Refusal {
    fn from(passed: RecordRefusal) -> Self {
        match passed {
            RecordRefusal::Unit(below) => Self::Unit(below),
            own @ (RecordRefusal::AmountOverflow
            | RecordRefusal::LineBelowOne
            | RecordRefusal::LineOverflow
            | RecordRefusal::CountOverflow
            | RecordRefusal::VersionBelowOne
            | RecordRefusal::VersionOverflow
            | RecordRefusal::VersionOfAnotherUnit
            | RecordRefusal::VersionWithoutChange
            | RecordRefusal::HoldingBelowZero
            | RecordRefusal::HoldingAboveZero
            | RecordRefusal::StartWithoutFact
            | RecordRefusal::RowForeign
            | RecordRefusal::UnitUnknown
            | RecordRefusal::UnitAlreadyStarted
            | RecordRefusal::VersionNotOfItsChain
            | RecordRefusal::UnitNotYours
            | RecordRefusal::StanceUnknown
            | RecordRefusal::PermitUnknown
            | RecordRefusal::ModHalfStored
            | RecordRefusal::FactAttributeRepeated
            | RecordRefusal::ModdingUnknown) => Self::Record(own),
        }
    }
}

impl From<base::fact::Repeated> for Refusal {
    fn from(repeated: base::fact::Repeated) -> Self {
        match repeated {
            base::fact::Repeated::Attribute => Self::FactAttributeRepeated,
        }
    }
}
