//! A product's own users, signed in through a token key (ADR 0005:71: "token key = a publishable key bound to allowed origins plus trusted
//! issuers, for a product's own users"; docs/defects.md row 128).
//!
//! A token key is asked for by an agent of a wall that reads the whole of it. The front draws a key of its own for it, the usher's, and
//! keeps it as it keeps a project's keeper (ADR 0005 section 4): a unit of the platform wall, its seed a sensitive fact the engine seals.
//! The answer holds the public half alone. It signs nothing until the wall's own signed acts start its agent, give it the grants Start,
//! Join and BeginKey, join it to each role and begin its key (ADR 0009: the creating agent signs): so a developer opts in on their wall,
//! the wall's record shows it, and the end of that key stops every sign-in.
//!
//! The type is the limit of the key's use: an `Usher` is made and opened here alone, its seed is private, and the only acts it signs are
//! a user's start, their joining of a role and their key's beginning. The engine limits it as well, by the grants it holds: it gives no
//! user a grant it does not hold itself (ADR 0009: "An agent may grant only what it holds").
//!
//! A sign-in is proven by its ID token (`crate::token`). One act holds one operation (design.md 4.2), so a first sign-in is the start, a
//! join for each role and the key's beginning, in that order: until the last, the user's agent has no key and can do nothing, and a
//! sign-in that stopped part way is finished by the next (design.md section 6, Jobs). A user's agent has the id their issuer and subject
//! give under the wall's key, so a returning user is found by one keyed read and two first sign-ins at once start one agent.

mod adding;
mod asking;
mod device;
mod held_to_wall;
mod identity;
mod joining;
mod listing;
mod proving;
mod shown;
pub mod sign_in_ask;
mod signing;
mod signing_in;
mod standing;
mod starting;
mod terms_reading;
pub mod terms;
pub mod usher;

pub use sign_in_ask::SignInAsk;
pub use terms::Terms;
pub use usher::Usher;
