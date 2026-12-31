//! Bar 11, compile proof, for the five items: each program of `programs/` and each membership program of
//! tests/compile-proof/programs/unit is compiled alone by `rustc` against the library crates this target was built with; a program
//! that must not compile names the error code it must draw, and a program that must compile is its twin. The harness of
//! tests/compile-proof (its generated corpus and its controls) is not run here: it builds each crate again and needs a download
//! this sandbox bans, so this check is the programs of the items compiled one at a time, not that harness.

use compile_proof::alone;
use std::path::{Path, PathBuf};
use support::failure::Failure;

fn programs_of(dir: &Path, prefix: &str) -> Result<Vec<PathBuf>, Failure> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|why| Failure::file(dir, why))? {
        let path = entry.map_err(|why| Failure::file(dir, why))?.path();
        let file = path.file_name().and_then(|file| file.to_str()).map(str::to_owned).ok_or_else(|| Failure::missing("file name in text", &path))?;
        if file.starts_with(prefix) && path.extension().is_some_and(|kind| kind == "rs") {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

#[test]
fn compile_proof_each_program_of_the_items_is_compiled_alone_and_draws_what_it_names() -> Result<(), Failure> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let own = manifest.join("tests").join("gate7_membership").join("programs");
    let mut programs = programs_of(&own, "item")?;
    programs.extend(programs_of(&alone::programs().join("unit"), "kind-membership-")?);
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("gate7-membership-programs");
    let mut wrong = Vec::new();
    for program in &programs {
        match alone::check(program, &["unit", "operators", "base"], &out) {
            Ok(said) => support::say!("held   {said}"),
            Err(said) => {
                support::say!("BROKEN {said}");
                wrong.push(said);
            }
        }
    }
    support::say!("compile proof of the items: {} programs, {} broken", programs.len(), wrong.len());
    if wrong.is_empty() { Ok(()) } else { Err(Failure::standing("programs that did not do what their first line says", &wrong)) }
}
