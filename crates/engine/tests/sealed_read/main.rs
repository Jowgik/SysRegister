//! A sealed (sensitive) value has one way to be opened, inside the engine (founder, 2026-11-27: "we need the same as supabase"):
//! a rule over a sensitive fact is judged with the value opened, a read by a granted key returns it plain, and an erased value is
//! refused by a named code. The stored row stays ciphertext. No assert macro (clippy.toml): each test returns `Result<(), Failure>`.

mod common;
mod judged;
mod probe;
mod restated;
mod scene;
