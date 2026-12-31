//! The token key's wire shapes (ADR 0005:71: "token key = a publishable key bound to allowed origins plus trusted issuers, for a
//! product's own users"): the token key as its wall's first agent writes it, and an app user's sign-in. Declared once here; the front's
//! check of a sign-in against them is `serve::token`.
//!
//! A sign-in carries no secret of the user's: the browser makes an Ed25519 key pair, asks the developer's issuer for an `OpenID` Connect
//! ID token whose `nonce` is base64url(SHA-256(the public key)), and sends the publishable id, the ID token and the public key. Every
//! later act of the user is signed by that key (design.md E1); the engine never holds the private half.

pub mod body;
mod parsing;
pub mod sign_in;

pub use body::{AppUsersBody, IssuerBody, SignInBody, SignedInAnswer, TokenKeyAnswer, TokenKeyBody, TokenKeysAnswer};
pub use sign_in::SignIn;
