//! The versions fix lane (ADR 0004, faults 1 to 4 of docs/runs/2026-11-18/gate7-versions.md): a mod of every class above the atoms
//! reports what it does (fault 3), the judgment of a mod asks every block that contains the unit (fault 2), and a refused move
//! names every unit and node that blocks it (fault 1). Each check has its good case beside its refusal. No assert macro
//! (clippy.toml): each check returns `Result<(), Failure>`.

mod common;
mod fixture;
mod modded;
mod named;
mod scene;
mod shifts;
