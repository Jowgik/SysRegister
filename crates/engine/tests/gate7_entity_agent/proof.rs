//! Compile proof (bar 11), each program alone: a program of tests/compile-proof/programs, or of this target's own `programs`, is
//! compiled by `rustc` against the crates this test was built with, and its first line says what must come of it: `// expect:
//! compiles`, or `// expect: <error code> <text>`. The harness of tests/compile-proof is not run (it needs a banned download); this
//! compiles each named program and nothing else.

use compile_proof::alone;
use std::path::Path;

/// Every program of `names`, each `own/<file>` of this target's own programs or `<crate>/<file>` of the workspace's, compiled alone
/// by the one driver (`compile_proof::alone`): the item's compile proof.
pub(crate) fn run_programs(item: u8, names: &[&str]) -> Result<(), String> {
    let named: Vec<(&str, &str)> = names.iter().map(|name| name.split_once('/').ok_or_else(|| format!("{name}: no folder"))).collect::<Result<_, _>>()?;
    alone::all(&item.to_string(), &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gate7_entity_agent/programs"), &Path::new(env!("CARGO_TARGET_TMPDIR")).join("gate7-entity-agent-programs"), &named, &alone::ENGINE)
}
