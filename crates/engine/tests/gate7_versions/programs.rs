//! Compile proof (core-rules.md bar 11) for the three items: each program that must not compile is compiled alone by `rustc` against the
//! workspace crates this target was built with, and must be refused with the error it names on its first line, beside a program that
//! compiles. The harness of tests/compile-proof builds a project per program and downloads a crate; it was not run, and this check
//! calls the compiler directly, once per program, never together with another.

use compile_proof::alone;
use std::path::Path;
use support::failure::Failure;

/// Every program of `named`, each compiled alone by the one driver (`compile_proof::alone`): `("own", file)` of this target's own
/// programs, `(crate, file)` of the workspace's.
pub(crate) fn all(item: &str, named: &[(&str, &str)]) -> Result<(), Failure> {
    alone::all(item, &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gate7_versions/programs"), &Path::new(env!("CARGO_TARGET_TMPDIR")).join("gate7-versions-programs"), named, &alone::ENGINE)
}
