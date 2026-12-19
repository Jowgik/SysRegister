//! The attribute id of a fact name (ADR 0005 section 5; founder, 2026-11-27: "a developer coming from supabase will be fucked"
//! with ids on the wire, "we have some unfamiliar concepts. though our design is better, we must find a way to do it"). A developer
//! writes and reads facts by their names; the engine's facts are stated by attribute ids. One name in one project is one id, made by the
//! engine's one derivation of an id from what it holds (`base::id::derived`) over the project's wall and the name, so the same file
//! gives the same ids on every deploy and on every replay (deterministic) and no table of names stands beside the record (SSOT). The
//! project's own declarations are the proof that a name was declared: a name whose derived id the project does not declare is refused,
//! never guessed (`resolve`).

pub mod project_names;
pub mod shown_name;

pub use project_names::Names;
pub use shown_name::name_of;
