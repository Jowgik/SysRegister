//! Gate 7, versions and mods (docs/design-gates.md, "Versions and mods", design.md 4.7): the three items, each held to the fifteen bars
//! of docs/design/core-rules.md by its own checks, named `<bar>_i<item>_...`. Item 1: a developer's kinds are held once in the
//! project, and each wall takes a version by its own sealed move act holding the whole version. Item 2: a move may skip versions, is
//! judged against the version moved to, and is refused naming every unit or node that blocks it. Item 3: a unit's mod may add,
//! tighten or loosen, judged against every block that contains the unit.
//! Bar 12 (compatibility) is N/A before a first release (core-rules.md row 12). Bar 13 (mutant) is out by the founder's word ("keep
//! mutation test out till I allow"). No assert macro (clippy.toml): each check returns `Result<(), Failure>` (`support::failure`).

mod common;
mod fixture;
mod i1;
mod i2;
mod i3;
mod programs;
#[path = "../gate7_kinds/replay.rs"]
mod replay;
mod scene;
