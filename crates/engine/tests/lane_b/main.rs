//! Lane B (ADR 0004, founder 2026-11-18: "fix the F1-F8"; F2): every node has a kind, held once in its version, with no `Option`:
//! a node begun with no kind does not compile, the column is NOT NULL, and a stored row with none is refused. Each check is named
//! `<bar>_b_...` for its bar of docs/design/core-rules.md. Bar 12 (compatibility) is N/A before a first release (core-rules.md row 12),
//! bar 13 (mutant) is out by the founder's word, bar 15 (privacy) is N/A for this fault (docs/runs/2026-11-18/lane-b.md). No assert
//! macro (clippy.toml): each check returns `Result<(), Failure>` (`support::failure`).

mod b;
mod common;
mod programs;
#[path = "../gate7_kinds/replay.rs"]
mod replay;
mod scene;
