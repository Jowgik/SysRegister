//! Gate 7, the call's expansion (docs/design.md 4.1, 4.2 and 4.5): piece 1, a call of an operation kind whose steps are a Start and a
//! Join and no State, and the fact of the node it begins. Each check is named by its bar (docs/design/core-rules.md), `<bar>_e1_...`.
//! Bar 12 (compatibility) is N/A before a first release (core-rules.md row 12); bars 13 (mutant), 14 (load) and 15 (privacy) wait for
//! the kinds by the founder's word ("privacy, load and mutant can wait till we have kinds"). No assert macro (clippy.toml): each check
//! returns `Result<(), Failure>`.

mod common;
mod e1;
mod programs;
#[path = "../call_binding/replay.rs"]
mod replay;
mod scene;
