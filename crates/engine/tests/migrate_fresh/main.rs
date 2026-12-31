//! A fresh database applies every schema step: the migrator makes the migrations table with no verdict column yet, and the
//! founded-walls check before row security reads only the recorded step numbers, not that column (defects.md rows 127 and 119;
//! ADR 0013). No assert macro (clippy.toml): the check returns `Result<(), Failure>` (`support::failure`).

use fixture::lane::lane;
use fixture::outcome::run;
use support::failure::Failure;

#[test]
fn deterministic_a_fresh_database_applies_every_schema_step() -> Result<(), Failure> {
    run(async {
        let _lane = lane().await?;
        Ok(())
    })
}
