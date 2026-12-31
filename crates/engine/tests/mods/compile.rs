//! Bar 11, compile proof: what a mod's judgment returns is made only by the judge, and every cause of a mod is named where it is read.
//! Each program in `programs/` is compiled alone by rustc against the built crates and does what its first line says: it compiles, or it
//! is refused with the error code and message named there.

use compile_proof::alone;
use std::path::Path;
use support::failure::Failure;

#[test]
fn compile_proof_a_judged_mod_is_made_only_by_the_judge_and_every_cause_of_a_mod_is_named_where_it_is_read() -> Result<(), Failure> {
    alone::all(
        "mods",
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/mods/programs"),
        &Path::new(env!("CARGO_TARGET_TMPDIR")).join("mods-programs"),
        &[
            ("own", "a-judged-mod-is-made-by-the-judge.rs"),
            ("own", "a-mod-cause-match-leaves-a-cause-out.rs"),
            ("own", "an-unmodded-match-leaves-a-cause-out.rs"),
            ("own", "a-mod-cause-match-names-every-cause-compiles.rs"),
            ("own", "a-restated-mod-is-judged-by-its-door-compiles.rs"),
        ],
        &alone::ENGINE,
    )
}
