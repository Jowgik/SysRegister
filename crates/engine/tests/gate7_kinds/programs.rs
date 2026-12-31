//! Compile proof (core-rules.md bar 11) for the four items: each program that must not compile is compiled alone by `rustc` against the
//! workspace crates this target was built with, and must be refused with the error it names on its first line, beside a program that
//! compiles. The harness of tests/compile-proof builds a project per program and downloads a crate; it was not run, and this check
//! calls the compiler directly, once per program, never together with another.

use compile_proof::alone;
use std::path::Path;
use support::failure::Failure;

/// Every program of `named`, each compiled alone by the one driver (`compile_proof::alone`): `("own", file)` of this target's own
/// programs, `(crate, file)` of the workspace's.
fn all(item: &str, named: &[(&str, &str)]) -> Result<(), Failure> {
    alone::all(item, &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gate7_kinds/programs"), &Path::new(env!("CARGO_TARGET_TMPDIR")).join("gate7-kinds-programs"), named, &alone::ENGINE)
}

#[test]
fn compile_proof_i1_the_generic_classes_are_closed_and_an_agent_is_one_kind_of_every_actor() -> Result<(), Failure> {
    all(
        "i1",
        &[
            ("own", "class-match-leaves-a-class-out.rs"),
            ("own", "class-match-names-every-class-compiles.rs"),
            ("own", "held-match-leaves-a-kind-out.rs"),
            ("own", "held-match-names-every-kind-compiles.rs"),
            ("unit", "agent-of-a-person-is-no-kind-of-its-own.rs"),
            ("unit", "agent-types-are-send-and-sync-compiles.rs"),
            ("unit", "kind-types-are-send-and-sync-compiles.rs"),
        ],
    )
}

#[test]
fn compile_proof_i2_a_start_with_no_kind_does_not_compile() -> Result<(), Failure> {
    all(
        "i2",
        &[
            ("engine", "a-start-takes-its-kind-when-it-is-made.rs"),
            ("engine", "a-kinded-is-made-only-by-its-constructor.rs"),
            ("engine", "a-founding-act-carries-the-kind-of-its-first-agent.rs"),
            ("unit", "unit-without-its-kind.rs"),
            ("unit", "kind-unit-realized-by-its-version-compiles.rs"),
            ("own", "a-node-is-begun-with-its-kind.rs"),
        ],
    )
}

#[test]
fn compile_proof_i3_the_kind_and_version_of_a_unit_are_made_once_by_their_constructor() -> Result<(), Failure> {
    all(
        "i3",
        &[
            ("own", "under-is-made-only-by-its-constructor.rs"),
            ("own", "a-start-is-begun-with-its-kind.rs"),
            ("own", "a-start-is-begun-with-its-kind-compiles.rs"),
            ("record", "start-carries-no-kind.rs"),
            ("engine", "a-kinded-is-made-only-by-its-constructor.rs"),
        ],
    )
}

#[test]
fn compile_proof_i4_the_door_of_a_kinds_checks_names_every_class_and_a_call_is_made_from_its_kind() -> Result<(), Failure> {
    all(
        "i4",
        &[
            ("own", "held-match-leaves-a-kind-out.rs"),
            ("own", "held-match-names-every-kind-compiles.rs"),
            ("engine", "a-call-of-an-operation-kind-is-made-only-from-its-kind.rs"),
            ("engine", "a-statement-is-built-by-the-engine-alone.rs"),
            ("engine", "row-sent-without-its-transaction.rs"),
            ("unit", "kind-operation-without-its-expansion.rs"),
            ("unit", "kind-entity-without-its-first-state.rs"),
        ],
    )
}
