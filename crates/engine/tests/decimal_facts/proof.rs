//! Compile proof (bar 11) of a decimal fact, each program alone: a program of this target's own `programs` is compiled by `rustc`
//! against the crates this test was built with, by the one driver (`compile_proof::alone`), and its first line says what must come
//! of it: `// expect: compiles`, or `// expect: <error code> <text>`.

use crate::common::Failure;
use compile_proof::alone;
use std::fs;
use std::path::{Path, PathBuf};

/// This target's own programs.
fn own() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/decimal_facts/programs")
}

#[test]
fn compile_proof_a_decimal_is_made_only_by_its_parser_and_a_scale_past_eighteen_has_no_case() -> Result<(), Failure> {
    alone::all(
        "decimal",
        &own(),
        &Path::new(env!("CARGO_TARGET_TMPDIR")).join("decimal-facts-proof"),
        &[
            ("own", "decimal-built-without-its-parser.rs"),
            ("own", "decimal-fact-value-built-directly.rs"),
            ("own", "decimal-scale-nineteen.rs"),
            ("own", "decimal-made-by-its-parsers-compiles.rs"),
        ],
        &alone::ENGINE,
    )
}

#[test]
fn compile_proof_order_a_decimal_takes_equal_the_order_operators_and_between_and_no_span_operator_implies_or_second_order() -> Result<(), Failure> {
    let mut named: Vec<(&str, String)> = [
        "decimal-ordered-by-the-operators-compiles.rs",
        "decimal-has-no-span-operator.rs",
        "decimal-has-no-implies.rs",
        "decimal-has-no-second-order.rs",
    ]
    .iter()
    .map(|file| ("own", (*file).to_owned()))
    .collect();
    let operators = alone::programs().join("operators");
    let mut theirs = Vec::new();
    for entry in fs::read_dir(&operators).map_err(|failed| Failure::file(&operators, failed))? {
        let path = entry.map_err(|failed| Failure::file(&operators, failed))?.path();
        let source = fs::read_to_string(&path).map_err(|failed| Failure::file(&path, failed))?;
        if source.starts_with("// expect: E0277") {
            let file = path.file_name().and_then(|file| file.to_str()).ok_or_else(|| Failure::missing("name of the program's file", &path))?;
            theirs.push(("operators", file.to_owned()));
        }
    }
    theirs.sort();
    support::say!("compile_proof: decimal order: {} programs of tests/compile-proof/programs/operators expect E0277", theirs.len());
    named.extend(theirs);
    let pairs: Vec<(&str, &str)> = named.iter().map(|(folder, file)| (*folder, file.as_str())).collect();
    alone::all("decimal order", &own(), &Path::new(env!("CARGO_TARGET_TMPDIR")).join("decimal-order-proof"), &pairs, &alone::ENGINE)
}
