//! A fact declaration with its type and its limits (founder-rulings.md#atoms-and-units, 2026-11-12: "add number.";
//! "phone=abc accepted fails my corrected test.", "limits must be set to pass my enforced test", "not checked fails my
//! enforced test."). A fact's value is one of six types, and every declaration carries the limits its type takes: a range
//! for a time, an amount or a number, the allowed values for a yes/no, a format and a length (and, if stated, the allowed
//! values) for text, a length for bytes. A declaration without the limits of its type does not parse. A fact is checked by
//! one call, `FactDeclaration::check`, and only that call makes a `CheckedFact`. Nothing here names who holds the fact: a
//! unit's fact and a node's fact are held to the same declaration ("no, fix it. everything must be typed sealed and
//! hased."). A format is a set of typed character classes, never a pattern language. The functions are pure: the engine
//! reads the rows and hands them in.

mod admit;
pub mod allowed;
pub mod approval;
mod approve;
mod check;
pub mod checked;
pub mod choices;
mod choices_bytes;
pub mod class;
mod class_holds;
pub mod decimal_limits;
pub mod declaration;
mod declare;
pub mod end;
pub mod given;
mod hash_fields;
pub mod limits;
mod limits_bytes;
mod limits_parse;
pub mod row;
pub mod span;
pub mod stated;
pub mod text_limits;
mod within;

pub use allowed::{Allowed, Bound};
pub use approval::Approval;
pub use checked::CheckedFact;
pub use choices::{Choices, ChoicesCase};
pub use class::Class;
pub use decimal_limits::DecimalLimits;
pub use declaration::FactDeclaration;
pub use end::FactEndRow;
pub use given::CheckedFacts;
pub use limits::{Limits, Parts};
pub use row::FactDeclarationRow;
pub use span::Span;
pub use stated::{Stated, StatedChoices, StatedLimits};
pub use text_limits::TextLimits;
