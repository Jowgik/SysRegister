//! Bar 11, compile proof, of the pin a modded unit is judged under: its mod enters only from a kind property (`Pin::under`) and the
//! kind it holds its unit to is read only inside the engine. Each program in `pin_programs/` is compiled alone by rustc against the
//! built crates and does what its first line says: it compiles, or it is refused with the error code and message named there.

use compile_proof::alone;
use std::path::Path;
use support::failure::Failure;

#[test]
fn compile_proof_a_pin_takes_its_mod_only_from_a_kind_property_and_the_kind_it_holds_its_unit_to_is_read_only_inside_the_engine() -> Result<(), Failure> {
    alone::all(
        "pin",
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/unit_mod/pin_programs"),
        &Path::new(env!("CARGO_TARGET_TMPDIR")).join("unit-mod-pin-programs"),
        &[
            ("own", "a-pin-takes-a-mod-only-from-a-kind-property.rs"),
            ("own", "the-kind-a-pin-holds-its-unit-to-is-read-only-inside-the-engine.rs"),
            ("own", "a-pin-made-from-a-modded-kind-property-compiles.rs"),
        ],
        &alone::ENGINE,
    )
}
