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
    alone::all(item, &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gate7_operation/programs"), &Path::new(env!("CARGO_TARGET_TMPDIR")).join("gate7-operation-programs"), named, &alone::ENGINE)
}

#[test]
fn compile_proof_i1_a_call_names_its_kind_and_hands_in_none_and_only_the_writer_expands_it() -> Result<(), Failure> {
    all(
        "i1",
        &[
            ("own", "a-call-takes-no-kind-body.rs"),
            ("own", "a-call-names-its-kind-by-its-text-compiles.rs"),
            ("own", "a-call-is-expanded-only-by-the-writer.rs"),
            ("own", "a-refusal-of-a-version-not-in-force-has-its-own-case.rs"),
            ("own", "a-refusal-of-a-version-not-in-force-compiles.rs"),
            ("engine", "a-call-of-an-operation-kind-is-made-only-from-its-kind.rs"),
            ("unit", "kind-operation-without-its-expansion.rs"),
            ("unit", "kind-operation-declared-with-its-expansion-compiles.rs"),
        ],
    )
}

#[test]
fn compile_proof_i2_a_path_has_one_amount_a_kind_sums_no_legs_of_its_own_and_the_judge_sums_them_in_one_place() -> Result<(), Failure> {
    all(
        "i2",
        &[
            ("own", "a-kind-sums-no-legs-of-its-own.rs"),
            ("own", "a-kind-declares-its-measures-compiles.rs"),
            ("own", "the-judge-sums-the-legs-in-one-place.rs"),
            ("record", "a-path-moves-one-amount-from-one-unit-to-another.rs"),
            ("record", "path-is-numbered-by-the-transaction.rs"),
            ("record", "holdings-are-made-only-from-nets.rs"),
        ],
    )
}

#[test]
fn compile_proof_i3_a_guard_is_the_operators_rule_held_in_the_operation_and_the_act_time_is_the_writers_own() -> Result<(), Failure> {
    all(
        "i3",
        &[
            ("own", "a-guard-is-judged-only-through-the-operation.rs"),
            ("own", "a-guard-is-judged-through-the-operation-compiles.rs"),
            ("unit", "operation-time-guard-as-a-bare-comparison.rs"),
            ("unit", "operation-time-guard-declared-by-the-operators-compiles.rs"),
            ("engine", "plan-time-is-the-writers.rs"),
            ("engine", "system-clock-takes-no-callers-time.rs"),
            ("engine", "replay-takes-no-callers-time.rs"),
        ],
    )
}
