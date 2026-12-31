//! Every refusal the declarations give: one variant per cause, each with its own code. A refusal of the abstract unit or of the
//! record unit passes up whole, keeping its own code. The codes JG061, JG062, JG065, JG067 and JG069 were the causes of a kind
//! (an unknown kind, a kind declared twice, a loop of parents, a unit with no kind row, other sides than its kind's); the kind
//! left the core (founder-rulings.md#fact-and-unit) and they are not reissued. JG064 (a command that declares or ends also
//! starts or changes a unit) is held by the compiler: a command is made to act or to declare, never both, so no refusal
//! exists for it and the code is not reissued. JG066 and JG072 (a type no fact value has) were one cause with the record's JG317 and are not reissued: the record owns it, `FactTypeUnknown`. A refusal is a value, never a panic and never a
//! string (founder-rulings.md#the-test, founder-rulings.md#no-sql-and-strict-code).

use record::refusal::Refusal as RecordRefusal;
use base::refusal::Refusal as UnitRefusal;
use crate::words::{Said, Words};

/// Why a declaration, or a fact against one, was refused.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refusal {
    /// The abstract unit refused (an id, a stored row).
    Unit(UnitRefusal),
    /// The record unit refused (a line number, a unit with no start).
    Record(RecordRefusal),
    /// A fact states an attribute that no declaration of its wall stands for (JG056).
    AttributeNotDeclared,
    /// A declaration cannot be ended while a unit holds a current fact of it (JG057).
    DeclarationInUse,
    /// An end names a declaration no row holds.
    DeclarationUnknown,
    /// The wall already has this attribute declared and not ended.
    AttributeAlreadyDeclared,
    /// A fact's value is of another type than the one its attribute is declared with.
    ValueTypeMismatch,
    /// The declaration was ended already: an end is made once.
    DeclarationEnded,
    /// A unit's line is in a measure no declaration of its wall stands for (JG068).
    MeasureNotDeclared,
    /// A measure declaration cannot be ended while a unit holds value in the measure (JG070).
    MeasureDeclarationInUse,
    /// The wall already has this measure declared and not ended (JG071).
    MeasureAlreadyDeclared,
}

impl From<UnitRefusal> for Refusal {
    fn from(refusal: UnitRefusal) -> Self {
        Self::Unit(refusal)
    }
}

impl From<RecordRefusal> for Refusal {
    fn from(refusal: RecordRefusal) -> Self {
        Self::Record(refusal)
    }
}

base::coded! {
    Refusal passes [Unit = 1, Record = 2]
    AttributeNotDeclared = base::Code::AttributeNotDeclared,
    DeclarationInUse = base::Code::DeclarationInUse,
    DeclarationUnknown = base::Code::DeclarationUnknown,
    AttributeAlreadyDeclared = base::Code::AttributeAlreadyDeclared,
    ValueTypeMismatch = base::Code::ValueTypeMismatch,
    DeclarationEnded = base::Code::DeclarationEnded,
    MeasureNotDeclared = base::Code::MeasureNotDeclared,
    MeasureDeclarationInUse = base::Code::MeasureDeclarationInUse,
    MeasureAlreadyDeclared = base::Code::MeasureAlreadyDeclared,
}

impl Refusal {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::Unit(passed) => passed.words(),
            Self::Record(passed) => passed.words(),
            Self::AttributeNotDeclared => Said::Own(Words::new("A fact states an attribute that no declaration of this organization stands for.", "Declare the attribute first, or use a declared attribute.")),
            Self::DeclarationInUse => Said::Own(Words::new("A declaration cannot end while a unit holds a current fact of it.", "Retract or change the units' facts of this attribute, then end the declaration.")),
            Self::DeclarationUnknown => Said::Own(Words::new("An end names a declaration no row holds.", "Check the attribute name and send an end for a declared attribute.")),
            Self::AttributeAlreadyDeclared => Said::Own(Words::new("This organization already has this attribute declared and not ended.", "Use the declared attribute, or end it before declaring it again.")),
            Self::ValueTypeMismatch => Said::Own(Words::new("A fact's value is of another type than its attribute is declared with.", "Send a value of the declared type.")),
            Self::DeclarationEnded => Said::Own(Words::new("The declaration was ended already; an end is made once.", "Do not end the declaration again.")),
            Self::MeasureNotDeclared => Said::Own(Words::new("A unit's line is in a measure no declaration of this organization stands for.", "Declare the measure first, or use a declared measure.")),
            Self::MeasureDeclarationInUse => Said::Own(Words::new("A measure declaration cannot end while a unit holds value in the measure.", "Move the value out of the measure, then end the declaration.")),
            Self::MeasureAlreadyDeclared => Said::Own(Words::new("This organization already has this measure declared and not ended.", "Use the declared measure, or end it before declaring it again.")),
        }
    }
}

/// Why a fact declaration, or a fact against one, was refused (founder-rulings.md#atoms-and-units: "phone=abc accepted fails
/// my corrected test.", "not checked fails my enforced test."). A refusal of the declarations that is not a limit's (an
/// attribute that is no id, an attribute declared twice, a value of another type) passes up whole as `Declaration`, keeping
/// its code. These causes are an enum of their own, not cases of `Refusal`; the engine's table of causes
/// (`crate::cause::Cause::of_declaration`) reads both, each refusal as the unit that owns its code.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum FactRefusal {
    /// A refusal of the declarations (or of a unit below them), passed up whole.
    Declaration(Refusal),
    /// A fact declaration lacks a limit its type takes: a text stated by its number with no format or a format of no
    /// class, or an empty set of allowed values (JG073). A range and a length are taken by every statement.
    LimitsMissing,
    /// A declaration's low limit is above its high one (JG074).
    LimitsReversed,
    /// A limit its type cannot hold: a length below 0 or over 1 MiB, a format bit no class has, a yes/no other than 0 or 1, a
    /// time before 1970, the lowest amount (JG075).
    LimitOutOfType,
    /// A limit its type does not take: a format or allowed values on a declaration that is not of text (JG076).
    LimitNotOfType,
    /// An allowed value of a text declaration is outside the declaration's own format or length (JG077).
    ChoiceOutsideLimits,
    /// An allowed value is stated twice (JG078).
    ChoiceRepeated,
    /// A text fact holds a character its declaration's format does not admit (JG079).
    FactOutsideFormat,
    /// A text or bytes fact is shorter than its declaration allows (JG080).
    FactTooShort,
    /// A text or bytes fact is longer than its declaration allows (JG081).
    FactTooLong,
    /// A time, amount or number fact is below its declaration's range (JG082).
    FactBelowRange,
    /// A time, amount or number fact is above its declaration's range (JG083).
    FactAboveRange,
    /// A yes/no or text fact is not one of its declaration's allowed values (JG084).
    FactNotAllowed,
    /// A decimal fact holds a scale other than the one its declaration states (JG085).
    FactScaleWrong,
}

impl From<Refusal> for FactRefusal {
    fn from(refusal: Refusal) -> Self {
        Self::Declaration(refusal)
    }
}

impl From<UnitRefusal> for FactRefusal {
    fn from(refusal: UnitRefusal) -> Self {
        Self::Declaration(Refusal::Unit(refusal))
    }
}

impl From<RecordRefusal> for FactRefusal {
    fn from(refusal: RecordRefusal) -> Self {
        Self::Declaration(Refusal::Record(refusal))
    }
}

base::coded! {
    FactRefusal passes [Declaration = 1]
    LimitsMissing = base::Code::LimitsMissing,
    LimitsReversed = base::Code::LimitsReversed,
    LimitOutOfType = base::Code::LimitOutOfType,
    LimitNotOfType = base::Code::LimitNotOfType,
    ChoiceOutsideLimits = base::Code::ChoiceOutsideLimits,
    ChoiceRepeated = base::Code::ChoiceRepeated,
    FactOutsideFormat = base::Code::FactOutsideFormat,
    FactTooShort = base::Code::FactTooShort,
    FactTooLong = base::Code::FactTooLong,
    FactBelowRange = base::Code::FactBelowRange,
    FactAboveRange = base::Code::FactAboveRange,
    FactNotAllowed = base::Code::FactNotAllowed,
    FactScaleWrong = base::Code::FactScaleWrong,
}

impl FactRefusal {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::Declaration(passed) => passed.words(),
            Self::LimitsMissing => Said::Own(Words::new("A fact declaration lacks a limit its type needs: a text needs a format and at least one allowed value.", "Give the declaration the format and allowed values its type takes.")),
            Self::LimitsReversed => Said::Own(Words::new("A declaration's low limit is above its high limit.", "Put the low limit at or below the high limit.")),
            Self::LimitOutOfType => Said::Own(Words::new("A limit is outside what its type can hold.", "Check the limit's range for its type.")),
            Self::LimitNotOfType => Said::Own(Words::new("A limit is of a kind its type does not take, such as a format or allowed values on a number.", "Remove limits the fact's type does not take.")),
            Self::ChoiceOutsideLimits => Said::Own(Words::new("An allowed value is outside the declaration's own format or length.", "Choose allowed values that fit the declaration's format and length.")),
            Self::ChoiceRepeated => Said::Own(Words::new("An allowed value is stated twice.", "List each allowed value once.")),
            Self::FactOutsideFormat => Said::Own(Words::new("A text fact has a character its declaration's format does not allow.", "Send text that fits the declared format.")),
            Self::FactTooShort => Said::Own(Words::new("A text or bytes fact is shorter than its declaration allows.", "Send a longer value.")),
            Self::FactTooLong => Said::Own(Words::new("A text or bytes fact is longer than its declaration allows.", "Send a shorter value.")),
            Self::FactBelowRange => Said::Own(Words::new("A time, amount or number fact is below its declaration's range.", "Send a value within the declared range.")),
            Self::FactAboveRange => Said::Own(Words::new("A time, amount or number fact is above its declaration's range.", "Send a value within the declared range.")),
            Self::FactNotAllowed => Said::Own(Words::new("A yes/no or text fact is not one of its declaration's allowed values.", "Send one of the values the declaration allows.")),
            Self::FactScaleWrong => Said::Own(Words::new("A decimal fact has another scale than its declaration states.", "Send a decimal with the declared number of digits after the point.")),
        }
    }
}
