//! Bar 11, compile proof: a unit's mod is made only by its parser (`Modded::of`) and enters a kind property only by `Under::modded`,
//! so no program builds a mod or a kind property field by field. Each program in `programs/` is compiled alone by rustc against the
//! built crates and does what its first line says: it compiles, or it is refused with the error code and message named there.

use compile_proof::alone;
use std::path::Path;
use support::failure::Failure;

#[test]
fn compile_proof_a_mod_and_a_kind_property_are_made_only_by_their_constructors() -> Result<(), Failure> {
    alone::all(
        "mod",
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/unit_mod/programs"),
        &Path::new(env!("CARGO_TARGET_TMPDIR")).join("unit-mod-programs"),
        &[
            ("own", "a-mod-is-made-only-by-its-parser.rs"),
            ("own", "a-kind-property-takes-its-mod-only-by-modded.rs"),
            ("own", "a-modded-kind-property-made-by-its-constructors-compiles.rs"),
        ],
        &alone::ENGINE,
    )
}
