//! Every refusal the abstract unit gives: one variant per cause, each with its own code. A refusal is a value, never a
//! panic and never a string (founder-rulings.md#the-test, founder-rulings.md#no-sql-and-strict-code).

use crate::words::{Said, Words};

/// Why the abstract unit refused.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refusal {
    /// Outside text naming an id is not a uuid.
    IdMalformed,
    /// An id is a uuid of another version or variant than RFC 9562 version 7.
    IdNotVersion7,
    /// The system clock reads before 1970-01-01.
    ClockBeforeEpoch,
    /// A time reads past what its field holds: 64 bits of microseconds, or the 48 bits of milliseconds of an id's time field.
    ClockBeyondRange,
    /// The writer's clock reads earlier than the last time it gave.
    ClockWentBack,
    /// A stored time is before 1970-01-01.
    TimeBeforeEpoch,
    /// A field of a leaf is longer than 4,294,967,295 bytes.
    FieldTooLong,
    /// A stored leaf is not 32 bytes.
    LeafNotThirtyTwoBytes,
    /// A row read back has no column of that name.
    StoredColumnMissing,
    /// A row read back holds null where its column holds a value.
    StoredNull,
    /// A row read back holds a value of another kind than its column's.
    StoredKindMismatch,
    /// A row's columns and values differ in number.
    StatementMismatch,
    /// A row's table has no name.
    StatementNoTable,
    /// A row read back holds bytes for an id that are not 16.
    StoredIdNotSixteenBytes,
    /// Outside text the store holds in a text column holds a NUL character, which no text column holds.
    TextHoldsNul,
    /// An amount is the lowest i64, which has no negation: amounts run from -9,223,372,036,854,775,807 to
    /// 9,223,372,036,854,775,807 minor units.
    AmountOutOfRange,
    /// A text value is longer than `text::LIMIT` bytes.
    TextTooLong,
    /// A bytes value is longer than `blob::LIMIT` bytes.
    BlobTooLong,
    /// A stated or stored fact type number is no type a fact value has.
    FactTypeUnknown,
    /// A stored value's bytes are not the width its tag takes.
    ValueBytesWrongLength,
    /// A stored flag is neither 0 nor 1.
    ValueFlagInvalid,
    /// A stored text is not UTF-8.
    ValueNotUtf8,
    /// A decimal's scale is outside 0 to 18 digits after the point.
    DecimalScaleTooLarge,
    /// A decimal's units are the lowest i64, which has no negation, or text whose units do not fit an i64.
    DecimalOutOfRange,
    /// Outside text is no decimal: it is not an optional minus, digits, and optionally a point with digits after it.
    DecimalMalformed,
    /// A stated table number names no table.
    TableUnknown,
    /// A stored refusal number is the code of no refusal of the table it is read by.
    CodeUnknown,
    /// A stored need number names no need of a fact declaration.
    NeedUnknown,
    /// A stored pass path's bytes are not whole steps of eight bytes (`Passed::from_stored`).
    PassageMalformed,
    /// A row read back holds bytes for a sixteen-byte value that is no id (a path node's place) that are not 16.
    StoredNotSixteenBytes,
    /// Stored bytes read by the one codec (`codec::Take`) are cut short, hold more than they should, a flag that is neither 0 nor 1 or a
    /// name that is not UTF-8.
    BodyMalformed,
    /// The bytes a caller sent (`codec::Caller`) are cut short, hold more than they should, a flag that is neither 0 nor 1 or a name that
    /// is not UTF-8.
    SentBodyMalformed,
    /// A need number a caller sent names no need of a fact declaration.
    SentNeedUnknown,
    /// The bytes of a value a caller sent are not the width its type takes.
    SentValueBytesWrongLength,
    /// A flag a caller sent as a yes/no value is neither 0 nor 1.
    SentValueFlagInvalid,
    /// A text value a caller sent is not UTF-8.
    SentValueNotUtf8,
}

crate::coded! {
    Refusal passes []
    IdMalformed = crate::Code::IdMalformed,
    IdNotVersion7 = crate::Code::IdNotVersion7,
    ClockBeforeEpoch = crate::Code::BaseClockBeforeEpoch,
    ClockBeyondRange = crate::Code::BaseClockBeyondRange,
    ClockWentBack = crate::Code::ClockWentBack,
    TimeBeforeEpoch = crate::Code::TimeBeforeEpoch,
    FieldTooLong = crate::Code::FieldTooLong,
    LeafNotThirtyTwoBytes = crate::Code::LeafNotThirtyTwoBytes,
    StoredColumnMissing = crate::Code::StoredColumnMissing,
    StoredNull = crate::Code::StoredNull,
    StoredKindMismatch = crate::Code::StoredKindMismatch,
    StatementMismatch = crate::Code::StatementMismatch,
    StatementNoTable = crate::Code::StatementNoTable,
    StoredIdNotSixteenBytes = crate::Code::StoredIdNotSixteenBytes,
    TextHoldsNul = crate::Code::TextHoldsNul,
    // The refusals of a fact's value and of an amount's minor units keep the codes the record unit gave them: the fact and
    // the amount are properties every atom stands on (founder-rulings.md#what-jowgik-is, one crate per atom), so they are here.
    AmountOutOfRange = crate::Code::AmountOutOfRange,
    TextTooLong = crate::Code::TextTooLong,
    BlobTooLong = crate::Code::BlobTooLong,
    FactTypeUnknown = crate::Code::FactTypeUnknown,
    ValueBytesWrongLength = crate::Code::ValueBytesWrongLength,
    ValueFlagInvalid = crate::Code::ValueFlagInvalid,
    ValueNotUtf8 = crate::Code::ValueNotUtf8,
    DecimalScaleTooLarge = crate::Code::DecimalScaleTooLarge,
    DecimalOutOfRange = crate::Code::DecimalOutOfRange,
    DecimalMalformed = crate::Code::DecimalMalformed,
    // The seal gave this code first; the table is the store's, which every atom's rows stand on.
    TableUnknown = crate::Code::TableUnknown,
    CodeUnknown = crate::Code::CodeUnknown,
    NeedUnknown = crate::Code::NeedUnknown,
    PassageMalformed = crate::Code::PassageMalformed,
    StoredNotSixteenBytes = crate::Code::StoredNotSixteenBytes,
    BodyMalformed = crate::Code::BaseBodyMalformed,
    SentBodyMalformed = crate::Code::SentBodyMalformed,
    SentNeedUnknown = crate::Code::SentNeedUnknown,
    SentValueBytesWrongLength = crate::Code::SentValueBytesWrongLength,
    SentValueFlagInvalid = crate::Code::SentValueFlagInvalid,
    SentValueNotUtf8 = crate::Code::SentValueNotUtf8,
}

impl Refusal {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::IdMalformed => Said::Own(Words::new("The text given for an id is not a uuid.", "Send the id as a uuid in its standard form.")),
            Self::IdNotVersion7 => Said::Own(Words::new("The id is not a version 7 uuid.", "Let the engine make the id, or send a version 7 uuid.")),
            Self::ClockBeforeEpoch => Said::Own(Words::new("The clock reads before 1970.", "Set the machine clock correctly and try again.")),
            Self::ClockBeyondRange => Said::Own(Words::new("A time is past the largest time the field holds.", "Use a time within the supported range.")),
            Self::ClockWentBack => Said::Own(Words::new("The writer's clock reads earlier than the last time it gave.", "Set the clock forward; an act's time cannot go back.")),
            Self::TimeBeforeEpoch => Said::Own(Words::new("A stored time is before 1970.", "Check the time given; times start at 1970.")),
            Self::FieldTooLong => Said::Own(Words::new("A field of a value is longer than 4,294,967,295 bytes.", "Send a smaller value.")),
            Self::LeafNotThirtyTwoBytes => Said::Own(Words::new("A stored value is not the 32-byte form the record expects.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::StoredColumnMissing => Said::Own(Words::new("A stored row has no column of the name read.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::StoredNull => Said::Own(Words::new("A stored row holds no value where a value is required.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::StoredKindMismatch => Said::Own(Words::new("A stored row holds a value of another kind than its column.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::StatementMismatch => Said::Own(Words::new("A stored statement's columns and values differ in number.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::StatementNoTable => Said::Own(Words::new("A stored row names no table.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::StoredIdNotSixteenBytes => Said::Own(Words::new("A stored id is not 16 bytes.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::TextHoldsNul => Said::Own(Words::new("A text holds a NUL character, which a text value does not allow.", "Remove the NUL character from the text and send it again.")),
            Self::AmountOutOfRange => Said::Own(Words::new("An amount is outside the allowed range of minor units.", "Send an amount from -9,223,372,036,854,775,807 to 9,223,372,036,854,775,807 minor units.")),
            Self::TextTooLong => Said::Own(Words::new("A text is longer than a text value allows.", "Send a shorter text.")),
            Self::BlobTooLong => Said::Own(Words::new("A bytes value is longer than a bytes value allows.", "Send fewer bytes.")),
            Self::FactTypeUnknown => Said::Own(Words::new("A fact's type number names no fact type.", "Use a fact type the record defines.")),
            Self::ValueBytesWrongLength => Said::Own(Words::new("A stored value's bytes are not the length its type takes.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::ValueFlagInvalid => Said::Own(Words::new("A stored yes/no value is neither 0 nor 1.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::ValueNotUtf8 => Said::Own(Words::new("A stored text is not valid UTF-8.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::DecimalScaleTooLarge => Said::Own(Words::new("A decimal has more than 18 digits after the point.", "Send a decimal with at most 18 digits after the point.")),
            Self::DecimalOutOfRange => Said::Own(Words::new("A decimal is outside the range its units allow.", "Send a decimal within the allowed range.")),
            Self::DecimalMalformed => Said::Own(Words::new("The text is not a decimal number.", "Send digits with an optional minus sign and an optional point followed by digits.")),
            Self::TableUnknown => Said::Own(Words::new("A table number names no table.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::CodeUnknown => Said::Own(Words::new("A stored refusal number names no refusal of its table.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::NeedUnknown => Said::Own(Words::new("A stored need number names no need of a fact declaration.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::PassageMalformed => Said::Own(Words::new("A stored pass path is not whole steps of eight bytes.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::StoredNotSixteenBytes => Said::Own(Words::new("A stored sixteen-byte value is not 16 bytes.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::BodyMalformed => Said::Own(Words::new("Stored bytes are cut short, hold extra bytes, or hold a flag or text of the wrong form.", "Report the organization and its act to the operator; the stored bytes were changed outside the engine.")),
            Self::SentBodyMalformed => Said::Own(Words::new("The bytes sent are cut short, hold extra bytes, or hold a flag or text of the wrong form.", "Send the command's bytes whole, as the SDK encodes them, with nothing after them.")),
            Self::SentNeedUnknown => Said::Own(Words::new("The fact declaration sent carries a need number that names no need.", "Send 1 for a fact a start may leave out or 2 for one it must state.")),
            Self::SentValueBytesWrongLength => Said::Own(Words::new("The bytes of a value sent are not the length its type takes.", "Send 8 bytes for a time, an amount or a number, 16 for a decimal and 1 for a yes/no.")),
            Self::SentValueFlagInvalid => Said::Own(Words::new("A yes/no value sent is neither 0 nor 1.", "Send the byte 1 for yes or 0 for no.")),
            Self::SentValueNotUtf8 => Said::Own(Words::new("A text value sent is not valid UTF-8.", "Send the text encoded as UTF-8.")),
        }
    }
}
