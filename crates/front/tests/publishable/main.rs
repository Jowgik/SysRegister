//! The publishable key over real HTTP (ADR 0005 section 4; founder, 2026-11-27: "we take supbase key model"): the front makes one per
//! environment beside the secret, shows it once, and begins it on no wall, because the grants it holds are not designed (design.md 4.5:
//! "how a grant is created after founding"; read rights are grants in the record). So every act and every read it signs is refused by the
//! wall's own keys with the engine's code, and it is never the service role. Tests use no assert macro (clippy.toml).
//! The harness and the product are the keys target's own, held once.

#[path = "../keys/harness.rs"]
mod harness;
#[path = "../keys/product.rs"]
mod product;
mod refused;
mod shown_once;
