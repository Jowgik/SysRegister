//! Compile proof (core-rules.md bar 11) for the node of a kind: each program that must not compile is compiled alone by `rustc` against the
//! workspace crates this target was built with, and must be refused with the error it names on its first line, beside a program that
//! compiles. The harness of tests/compile-proof builds a project per program and downloads a crate; it was not run, and this check
//! calls the compiler directly, once per program, never together with another.

use compile_proof::alone;
use std::path::Path;
use support::failure::Failure;

/// Every program of `named`, each compiled alone by the one driver (`compile_proof::alone`): `("own", file)` of this target's own
/// programs, `(crate, file)` of the workspace's.
fn all(item: &str, named: &[(&str, &str)]) -> Result<(), Failure> {
    alone::all(item, &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lane_b/programs"), &Path::new(env!("CARGO_TARGET_TMPDIR")).join("lane-b-programs"), named, &alone::ENGINE)
}

#[test]
fn compile_proof_b_a_node_begun_with_no_kind_does_not_compile() -> Result<(), Failure> {
    all(
        "b",
        &[
            ("own", "a-node-is-begun-without-its-kind.rs"),
            ("own", "a-node-is-begun-with-an-optional-kind.rs"),
            ("own", "a-node-row-is-read-with-an-optional-kind.rs"),
            ("own", "a-node-is-begun-with-its-kind-compiles.rs"),
            ("engine", "a-kinded-is-made-only-by-its-constructor.rs"),
        ],
    )
}
