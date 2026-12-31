//! The developer's keys, made by the front and shown once (ADR 0005 section 4; founder, 2026-11-27: "we take supbase key model",
//! "yes. agreed" to the secret shown once with Jowgik keeping only its public half, "no. this is bad design. why would we ask
//! something to download?"). A secret key is made by the owner's order (`keeper::Front::new_key`), never by a product's founding (founder,
//! 2026-12-29: "don't provision key unless user provisions it"): the front draws its seed, begins its public half on the project wall and
//! on its environment's wall, and puts the secret in the reply of that one call as `sreg_secret_` and the base64url of 80 bytes
//! (`Secret`). Jowgik keeps the public half only; a later read never shows the secret. Two other orders make a key: a developer joining
//! another developer's product (`found_sandbox`) and a deleted product's restore (`keeper::Front::keys_renewed`).
//!
//! A product has no publishable key (founder, 2026-12-29: "Yes. no publishable key."): an app's users act through the token key's sign-in,
//! each as an agent of their own (`app_users`).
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
pub mod found_sandbox;
pub mod half;
mod half_on_wall;
pub mod home;
mod key_attribute;
pub mod key_of;
pub mod kind;
pub mod made;
mod made_shown;
mod place;
pub mod place_ask;
pub mod place_proof;
mod place_shown;
pub mod placed;
pub mod secret;
mod secret_parsing;
mod secret_signing;
mod secret_text;

pub use answers::{HomeAnswer, PlaceAnswer};
pub use half::Half;
pub use home::Home;
pub use kind::{SECRET_PREFIX, SECRET_PREFIX_BEFORE};
pub use made::Made;
pub use place_ask::PlaceAsk;
pub use place_proof::prove_place;
pub use placed::Placed;
pub use secret::Secret;
