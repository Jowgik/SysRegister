//! Gate 7, Membership (docs/design-gates.md, "Membership"; design.md section 3): the five items, each against the fifteen bars of
//! design/core-rules.md. Every check is named by its bar and its item, and asserts the refusal that came back by its code. No assert
//! macro (clippy.toml): each returns `Result<(), Failure>`.

mod checks;
mod common;
mod compile;
mod extra;
mod fixture;
mod item1;
mod item2;
mod item3;
mod item4;
mod item5;
mod private_limit;
