//! Compile proof (core-rules.md bar 11) for the bound call: each program that must not compile is compiled alone by `rustc` against the
//! workspace crates this target was built with, and must be refused with the error it names on its first line, beside a program that
//! compiles. The harness of tests/compile-proof builds a project per program and downloads a crate; it was not run, and this check
//! calls the compiler directly, once per program, never together with another.

use crate::common::Failure;
use compile_proof::alone;
use std::path::Path;

/// Every program of `named`, each of this target's own programs, compiled alone by the one driver (`compile_proof::alone`).
pub(crate) fn all(named: &[&str]) -> Result<(), Failure> {
    let pairs: Vec<(&str, &str)> = named.iter().map(|file| ("own", *file)).collect();
    alone::all("own", &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/call_binding/programs"), &Path::new(env!("CARGO_TARGET_TMPDIR")).join("call-binding-programs"), &pairs, &alone::ENGINE)
}

#[test]
fn compile_proof_a_call_is_built_with_no_change_set_and_a_step_only_from_its_parts_and_an_expansion_only_by_the_writer() -> Result<(), Failure> {
    all(&[
        "a-call-takes-no-start.rs",
        "a-call-takes-no-change.rs",
        "a-call-takes-no-path.rs",
        "a-call-takes-no-membership.rs",
        "a-call-names-its-kind-compiles.rs",
        "an-expansion-is-made-only-by-the-writer.rs",
        "a-step-is-made-only-from-its-parts.rs",
        "a-step-takes-a-parameter-not-a-value.rs",
        "a-step-bound-to-its-parts-compiles.rs",
    ])
}

/// Every program of `named`, as `all`, for the tests of the unit parameter.
pub(crate) fn all_of(named: &[&str]) -> Result<(), Failure> {
    all(named)
}
