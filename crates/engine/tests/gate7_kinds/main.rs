//! Gate 7, the generic unit kinds (docs/design-gates.md, "Generic unit kinds"): the four items, each held to the fifteen bars of
//! docs/design/core-rules.md by its own checks, named `<bar>_i<item>_...`. Item 1: each atom has its generic unit kind in the crates,
//! plus Agent, and nothing else is one. Item 2: every unit has a kind, a start with none does not compile, and none reaches the
//! store. Item 3: a unit's kind and version are a property of the unit, held once in its version and covered by its hash. Item 4: the
//! writer runs each kind's own checks on every act, through one door, for every unit the act starts or changes.
//! Bar 12 (compatibility) is N/A before a first release (core-rules.md row 12). Bar 13 (mutant) is out by the founder's word ("keep
//! mutation test out till I allow"). No assert macro (clippy.toml): each check returns `Result<(), Failure>`.

mod common;
mod i1;
mod i2;
mod i3;
mod i4;
mod programs;
mod replay;
mod scene;
