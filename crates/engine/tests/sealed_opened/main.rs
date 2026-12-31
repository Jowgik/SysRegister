//! The granted read of a sealed (sensitive) value (founder, 2026-11-27: "agreed wtih service role / agreed with no plain text. we must
//! respect our promises", "we need the same as supabase"): the developer's secret key, the service role, is given the value opened;
//! every other reader the sealed bytes; an erased value is refused. The scene is the `sealed_read` scene, shared by path, not copied.
//! No assert macro (clippy.toml): each test returns `Result<(), Failure>`.

mod common;
mod erased;
mod granted;
#[path = "../sealed_read/scene.rs"]
mod scene;
