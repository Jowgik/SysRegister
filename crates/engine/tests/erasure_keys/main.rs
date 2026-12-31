//! The keys row 119 names (docs/defects.md row 119; ADR 0012): a typed command's begun node fact is sealed under its node's key,
//! a repeated refusal's copy is erased by a signed erasure act, and a sealed command replays as stored. No assert macro
//! (clippy.toml): each check returns `Result<(), Failure>`.

mod act_facts;
mod begun;
mod bodies;
mod common;
mod refused;
mod repeat;
mod replay;
#[path = "../sealed_read/scene.rs"]
mod scene;
mod written_erase;
