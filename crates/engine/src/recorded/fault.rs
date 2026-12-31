//! What the recorded commands refuse (docs/design.md, section 9): a stored command that cannot be read back, and a record that
//! does not hold what a command made. One variant and one code per cause, JG680 to JG699, inside the engine's range.

use crate::words::Words;

/// Why a stored command or a record of commands was refused.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fault {
    /// The stored bytes end before the command does.
    Truncated,
    /// The stored bytes go on after the command ends.
    Trailing,
    /// A case number in the bytes names no case of the command.
    CaseUnknown,
    /// A text in the bytes is not UTF-8.
    TextNotUtf8,
    /// A flag in the bytes is neither 0 nor 1.
    FlagInvalid,
    /// A count or a length does not fit the bytes' four.
    TooLong,
    /// A fixed-width field in the bytes has another width.
    WidthWrong,
    /// An act of the record has no stored command.
    CommandMissing,
    /// A stored command names an act no block of the record names.
    CommandUnsealed,
    /// A key of the origin began or ended by the act of no command of the record, or the founding act began none: the commands alone
    /// do not make the record again. A key a command began or ended is made again by that command.
    KeysChanged,
    /// A repeat of the record names a first refusal's transaction the record does not hold.
    RepeatWithoutFirst,
    /// A stored body, parsed again with the ids it stored, makes another transaction than the act it is stored with.
    TransactionDiffers,
    /// A stored body, parsed again, asks for more ids than its row stored.
    IdsExhausted,
    /// A stored body, parsed again, leaves ids of its row unused.
    IdsLeft,
    /// A stored command signed over a body was read as a command (`Command::decode`) where the wall's kinds are not at hand: its content
    /// is made only by the writer's parse of its body (`Sent::decode` reads it as the written command it is).
    BodyNeedsKinds,
    /// A record's first command, the founding of its wall, is a written body: the founding act is made in Rust by the engine.
    FoundingWritten,
    /// A case number in the bytes of a command a caller sent (`Command::decode_sent`) names no case of the command.
    SentCaseUnknown,
    /// A fixed-width field in the bytes of a command a caller sent has another width.
    SentWidthWrong,
    /// A caller sent, as a command, the bytes of one signed over a body: a body is sent as itself, with the claim that signs its hash.
    SentBodyNeedsKinds,
}

base::coded! {
    Fault passes []
    Truncated = base::Code::Truncated,
    Trailing = base::Code::Trailing,
    CaseUnknown = base::Code::CaseUnknown,
    TextNotUtf8 = base::Code::TextNotUtf8,
    FlagInvalid = base::Code::FlagInvalid,
    TooLong = base::Code::TooLong,
    WidthWrong = base::Code::WidthWrong,
    CommandMissing = base::Code::CommandMissing,
    CommandUnsealed = base::Code::CommandUnsealed,
    KeysChanged = base::Code::KeysChanged,
    RepeatWithoutFirst = base::Code::RepeatWithoutFirst,
    TransactionDiffers = base::Code::TransactionDiffers,
    IdsExhausted = base::Code::IdsExhausted,
    IdsLeft = base::Code::IdsLeft,
    BodyNeedsKinds = base::Code::BodyNeedsKinds,
    FoundingWritten = base::Code::FoundingWritten,
    SentCaseUnknown = base::Code::SentCaseUnknown,
    SentWidthWrong = base::Code::SentWidthWrong,
    SentBodyNeedsKinds = base::Code::SentBodyNeedsKinds,
}

impl Fault {
    /// What the fault says and the next step, beside its code. A fault is a record that does not read or does not hold what its commands
    /// made, found by the engine on a replay or a read: the next step is the operator's, never a retry of the act. The faults of a command
    /// a caller sent (`Sent..`) name the caller's own next step.
    #[must_use]
    pub const fn words(&self) -> Words {
        match self {
            Self::Truncated => Words::new("A stored command ends before the command does.", "Report the wall and its act to the operator; the row was changed outside the engine."),
            Self::Trailing => Words::new("A stored command goes on after the command ends.", "Report the wall and its act to the operator; the row was changed outside the engine."),
            Self::CaseUnknown => Words::new("A case number in a stored command names no case.", "Report the wall and its act to the operator; the row was changed outside the engine."),
            Self::TextNotUtf8 => Words::new("A text in a stored command is not UTF-8.", "Report the wall and its act to the operator; the row was changed outside the engine."),
            Self::FlagInvalid => Words::new("A flag in a stored command is neither 0 nor 1.", "Report the wall and its act to the operator; the row was changed outside the engine."),
            Self::TooLong => Words::new("A count or a length in a stored command does not fit the bytes' four.", "Report the wall and its act to the operator; the row was changed outside the engine."),
            Self::WidthWrong => Words::new("A fixed-width field in a stored command has another width.", "Report the wall and its act to the operator; the row was changed outside the engine."),
            Self::CommandMissing => Words::new("An act of the record has no stored command.", "Report the wall and its act to the operator; the row was removed outside the engine."),
            Self::CommandUnsealed => Words::new("A stored command names an act no block of the record names.", "Report the wall and its act to the operator; the record was changed outside the engine."),
            Self::KeysChanged => Words::new("The origin's keys changed after the founding by no command, so the commands alone do not make the record again.", "Report the wall to the operator; a key row was changed outside the engine."),
            Self::RepeatWithoutFirst => Words::new("A repeat in the record names a first refusal the record does not hold.", "Report the wall to the operator; the record was changed outside the engine."),
            Self::TransactionDiffers => Words::new("A stored body, parsed again with its stored ids, makes another transaction than the act it is stored with.", "Report the wall and its act to the operator; the stored ids were changed outside the engine."),
            Self::IdsExhausted => Words::new("A stored body, parsed again, asks for more ids than its row stored.", "Report the wall and its act to the operator; the stored ids were changed outside the engine."),
            Self::IdsLeft => Words::new("A stored body, parsed again, leaves ids of its row unused.", "Report the wall and its act to the operator; the stored ids were changed outside the engine."),
            Self::BodyNeedsKinds => Words::new("A stored command signed over a body was read as a command where the wall's kinds are not at hand.", "Read it as a written command (Sent::decode) and let the writer parse it under the wall's kinds."),
            Self::FoundingWritten => Words::new("The record's first command, the founding of its wall, is a written body.", "Report the wall to the operator; the founding act is made in Rust by the engine, never from a body."),
            Self::SentCaseUnknown => Words::new("A case number in the command sent names no case.", "Send the command's bytes as the SDK encodes them, each case under its own number."),
            Self::SentWidthWrong => Words::new("The hash that leads the sealed command sent is not 32 bytes.", "Send the command's bytes as the SDK encodes them, unsealed, or lead a sealed one with its 32-byte hash."),
            Self::SentBodyNeedsKinds => Words::new("The bytes sent as a command are those of an act signed over a body.", "Send the act's body as the request's body field, with its hash and its proof."),
        }
    }
}

