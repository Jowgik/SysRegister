//! The developer's keys, made by the front and shown once (ADR 0005 section 4; founder, 2026-11-27: "we take supbase key model",
//! "yes. agreed" to the secret shown once with Jowgik keeping only its public half, "no. this is bad design. why would we ask
//! something to download?"). A product's first two keys of its developer, Sandbox and Production, are made when the product's project
//! wall is founded: the front draws each seed, begins its public half on the project wall, and puts the secret in the reply of that one
//! call as `jk_secret_` and the base64url of 80 bytes (`Secret`). Jowgik keeps the public half only; a later read never shows the
//! secret. Each key made afterwards is made the same way by the owner's order (`keeper::Front::new_key`).
//!
//! Every wall the front founds this way (the project, then the live and the sandbox walls under it) is founded with the product's keeper
//! (`keeper`), the engine's own key of the project: it signs the founding act, begins the developer's keys' public halves there, and
//! stays, so a developer who lost every secret is made a new key. A wall a developer founded with their own key holds no keeper.
//!
//! A second factor is not required (ADR 0005 section 2; founder, 2026-11-27: "stripe and polar handle money and yet don't require
//! authenticator. we just provide dn"). When the portal sends one with a key act, `Front::factor_read` proves it, here before the
//! wall is founded and in `Front::apply` for a client-signed key act; no act is refused for its absence or its age.

mod answers;
mod declaring_of;
mod environment_home;
mod environment_wall;
mod factor;
mod found_environment;
mod found_project;
mod found_sandbox;
pub mod half;
mod half_on_wall;
pub mod home;
mod key_attribute;
mod key_of;
pub mod keyed;
pub mod kind;
pub mod made;
mod made_shown;
mod place;
pub mod place_ask;
mod place_proof;
mod place_shown;
pub mod placed;
pub mod secret;
mod secret_parsing;
mod secret_signing;
mod secret_text;

pub use answers::{HomeAnswer, PlaceAnswer};
pub use half::Half;
pub use home::Home;
pub use keyed::Keyed;
pub use kind::{KeyKind, PUBLISHABLE_PREFIX, PUBLISHABLE_PREFIX_BEFORE, SECRET_PREFIX, SECRET_PREFIX_BEFORE};
pub use made::Made;
pub use place_ask::PlaceAsk;
pub use placed::Placed;
pub use secret::Secret;
