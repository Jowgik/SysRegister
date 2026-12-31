//! Compile proof (bar 11) of G09 and G15: each program of `compile/` compiled alone by the one driver (`compile_proof::alone`)
//! against the crates this test was built with, and held to what its first line says.

use compile_proof::alone;
use std::path::Path;
use support::failure::Failure;

#[test]
fn compile_proof_g09_a_scope_and_a_grant_row_are_made_only_by_their_makers_and_every_clause_and_refusal_is_named() -> Result<(), Failure> {
    alone::all(
        "g09",
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/grant_stale/compile"),
        &Path::new(env!("CARGO_TARGET_TMPDIR")).join("grant-stale-g09"),
        &[
            ("own", "g09-clause-match-leaves-an-arm-out.rs"),
            ("own", "g09-control-compiles.rs"),
            ("own", "g09-grant-row-made-outside-the-engine.rs"),
            ("own", "g09-grant-row-scope-set-after.rs"),
            ("own", "g09-scope-refusal-match-leaves-an-arm-out.rs"),
        ],
        &alone::ENGINE,
    )
}

#[test]
fn compile_proof_g15_a_reading_is_made_only_from_a_version_row_read_back_and_every_read_refusal_is_named() -> Result<(), Failure> {
    alone::all(
        "g15",
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/grant_stale/compile"),
        &Path::new(env!("CARGO_TARGET_TMPDIR")).join("grant-stale-g15"),
        &[
            ("own", "g15-control-compiles.rs"),
            ("own", "g15-read-refusal-match-leaves-an-arm-out.rs"),
            ("own", "g15-reading-from-a-bare-number.rs"),
            ("own", "g15-reading-of-a-lent-row.rs"),
            ("own", "g15-reading-struct-literal.rs"),
        ],
        &alone::ENGINE,
    )
}
