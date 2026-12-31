//! What a refused move of a wall tells (founder, 2026-11-27: "refusal without suggestion is worthless"; design.md 4.7: "the refusal
//! names each one"): for each unit or node that breaks the version moved to, what breaks (the fact or the state, and the limit or the
//! step of the new version it fails) and the change that brings it to the new version. Each cause is a case of `Breaks`, matched in
//! full with no `_` arm, so a cause the judge comes to see is a case here before it compiles. A fact marked sensitive is named by
//! its attribute and its value is never put in a suggestion (`Said::Withheld`; design.md section 10).

mod breaking;
pub mod breaks;
pub mod limit;
pub mod said;
mod saying;
pub mod suggestion;

pub use breaks::Breaks;
pub use limit::Limit;
pub use said::Said;
pub use suggestion::Suggestion;
