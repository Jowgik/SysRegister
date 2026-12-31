//! Gate 7, the operation and the transaction (docs/design-gates.md, "Operation and Transaction"): the three items, each held to the
//! fifteen bars of docs/design/core-rules.md by its own checks, named `<bar>_i<item>_...`. Item 1: a call names its operation; the
//! writer expands it from the version in force on its wall, and any other version is refused. Item 2: value balances per measure
//! across the act, whatever kinds hold it. Item 3: a time guard holds before the timed act runs.
//! Bar 12 (compatibility) is N/A before a first release (core-rules.md row 12). Bar 13 (mutant) is out by the founder's word ("keep
//! mutation test out till I allow"). No assert macro (clippy.toml): each check returns `Result<(), Failure>` (`support::failure`). Beside the three items, a
//! job of several acts and its repair (design.md section 6, Jobs), whose repair is a call of an operation kind.

mod common;
mod i1;
mod i2;
mod i3;
mod job;
mod programs;
mod replay;
mod scene;
