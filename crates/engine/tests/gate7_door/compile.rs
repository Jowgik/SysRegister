//! Bar 11, compile proof, of the one door: a unit a path may name is started only with its kind (`Starting::new` takes one), an act's
//! content is made only by the engine from a command, so no caller hands the writer content of its own making, and the kind a unit is
//! judged by is resolved only inside the judge, through `Pin::modding`. Each program in `programs/` is compiled alone by rustc against
//! the built crates and does what its first line says: it compiles, or it is refused with the error code and message named there.
//! That every unit an act changes is judged, a path's two units among them, is an engine check, held by bars 1 to 10.

use compile_proof::alone;
use std::path::Path;
use support::failure::Failure;

#[test]
fn compile_proof_a_unit_a_path_names_has_a_kind_and_the_kind_it_is_judged_by_is_resolved_only_inside_the_judge() -> Result<(), Failure> {
    alone::all(
        "door",
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gate7_door/programs"),
        &Path::new(env!("CARGO_TARGET_TMPDIR")).join("gate7-door-programs"),
        &[
            ("own", "a-start-names-its-kind.rs"),
            ("own", "a-start-with-its-kind-compiles.rs"),
            ("own", "an-acts-content-is-made-only-inside-the-engine.rs"),
            ("own", "the-kind-a-unit-is-judged-by-is-resolved-only-inside-the-judge.rs"),
        ],
        &alone::ENGINE,
    )
}
