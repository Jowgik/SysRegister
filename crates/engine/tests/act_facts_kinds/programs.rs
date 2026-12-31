//! Compile proof (core-rules.md bar 11) for the act facts of the kinds: each program that must not compile is compiled alone by `rustc` against the
//! workspace crates this target was built with, and must be refused with the error it names on its first line, beside a program that
//! compiles. The harness of tests/compile-proof builds a project per program and downloads a crate; it was not run, and this check
//! calls the compiler directly, once per program, never together with another.

use compile_proof::alone;
use std::path::Path;
use support::failure::Failure;

/// Every program of `named`, each of this target's own programs, compiled alone by the one driver (`compile_proof::alone`).
pub(crate) fn all(item: &str, named: &[&str]) -> Result<(), Failure> {
    let pairs: Vec<(&str, &str)> = named.iter().map(|file| ("own", *file)).collect();
    alone::all(item, &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/act_facts_kinds/programs"), &Path::new(env!("CARGO_TARGET_TMPDIR")).join("act-facts-kinds-programs"), &pairs, &alone::ENGINE)
}
