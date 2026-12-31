//! Compile proof (core-rules.md bar 11) for the facts of the node a call begins: each program that must not compile is compiled alone by `rustc` against the
//! workspace crates this target was built with, and must be refused with the error it names on its first line, beside a program that
//! compiles. The harness of tests/compile-proof builds a project per program and downloads a crate; it was not run, and this check
//! calls the compiler directly, once per program, never together with another.

use compile_proof::alone;
use std::path::Path;
use support::failure::Failure;

/// Every program of `named`, each of this target's own programs, compiled alone by the one driver (`compile_proof::alone`).
fn all(named: &[&str]) -> Result<(), Failure> {
    let pairs: Vec<(&str, &str)> = named.iter().map(|file| ("own", *file)).collect();
    alone::all("own", &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gate7_expand/programs"), &Path::new(env!("CARGO_TARGET_TMPDIR")).join("gate7-expand-programs"), &pairs, &alone::ENGINE)
}

#[test]
fn compile_proof_e1_a_call_hands_in_no_node_and_no_fact_of_one_and_a_join_step_states_a_node_fact_only_from_a_parameter() -> Result<(), Failure> {
    all(&[
        "a-call-begins-no-node-of-the-callers.rs",
        "a-call-states-no-node-fact-of-the-callers.rs",
        "a-join-step-takes-a-parameter-not-a-value.rs",
        "a-start-and-join-kind-stating-its-node-fact-compiles.rs",
    ])
}
