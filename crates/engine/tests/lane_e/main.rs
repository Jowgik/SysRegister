//! Lane E: a stored command holds every part the writer judges (docs/design.md, section 9: "Every command is stored whole with the
//! act it made. Recovery applies the stored changes under the recorded versions and reproduces every row and hash"). Each check is
//! named by its bar (docs/design/core-rules.md) and returns `Result<(), Failure>` (`support::failure`), no assert macro (clippy.toml).
//!
//! The scene is the one of `tests/gate7_operation`, read through `#[path]` so there is one copy of it. Every module of that target is
//! declared here, because a scene module whose items this target does not call is dead code, and `#[allow]` is banned (ban 6); the
//! gate 7 checks therefore also run in this target, unchanged, and a run of the lane's checks is filtered by name.

#[path = "../gate7_operation/common.rs"]
mod common;
#[path = "../gate7_operation/i1.rs"]
mod i1;
#[path = "../gate7_operation/i2.rs"]
mod i2;
#[path = "../gate7_operation/i3.rs"]
mod i3;
#[path = "../gate7_operation/programs.rs"]
mod programs;
#[path = "../gate7_operation/replay.rs"]
mod replay;
#[path = "../gate7_operation/scene.rs"]
mod scene;
mod proof;
mod stored;
