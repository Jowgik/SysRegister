//! Compile proof (core-rules.md bar 11) of the stored command: each program is compiled alone by `rustc` against the workspace
//! crates this target was built with, and must be refused with the error its first line names, beside a program that compiles. The
//! harness of tests/compile-proof builds a project per program and downloads a crate; it was not run.

use compile_proof::alone;
use std::path::Path;
use support::failure::Failure;

#[test]
fn compile_proof_a_stored_command_has_one_pair_of_functions_and_no_view_of_its_parts_outside_the_engine() -> Result<(), Failure> {
    alone::all(
        "a",
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lane_e/programs"),
        &Path::new(env!("CARGO_TARGET_TMPDIR")).join("lane-e-programs"),
        &[
            ("own", "a-command-is-stored-and-read-back-by-one-pair-compiles.rs"),
            ("own", "the-view-of-a-commands-parts-is-the-commands-own.rs"),
            ("own", "a-call-is-read-part_by_part-only-inside-the-engine.rs"),
            ("own", "a-command-is-made-the-founding-act-only-by-the-store-it-was-read-from.rs"),
        ],
        &alone::ENGINE,
    )
}
