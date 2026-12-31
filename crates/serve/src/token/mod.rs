//! The token key's check of an app user's sign-in (ADR 0005:71: "token key = a publishable key bound to allowed origins plus trusted
//! issuers, for a product's own users"; founder, 2026-12-17: "proprietary. single tenant is ok. multi is part of proprietary. check
//! supabase"): one product's own users, under that product's walls.
//!
//! The front checks, each with its own refusal code: the page's origin is one the token key allows; the ID token's `iss` is an issuer
//! the key trusts, read before any key is looked for, so no address the token names is ever fetched; its signature holds under the
//! issuer's key it names, by an asymmetric algorithm alone (RS256, ES256, `EdDSA`), so no secret is shared with the issuer; its `aud`
//! names the key's audience for that issuer; `exp` and `nbf` against the wall's time; and its `nonce` is base64url(SHA-256(the device's
//! public key)), so the token was asked for that key and no other. What passes is a `SignedIn`, made here alone: the issuer, the
//! subject, the device's key, the ID token and the issuer's key it was checked under.
//!
//! What the wall stores of it (`crate::app_users`): the issuer in the clear and the subject as ciphertext, two facts of the user's agent,
//! and the device's public key; and, for a token key whose settings name a `tokenFact`, the ID token as ciphertext, in the act that begins
//! the device's key. The issuer's public key is kept once, on the token key's unit of the platform wall (`KeptKey`), and each act the
//! token key signs for a sign-in names it by its id, so a replay checks each kept token under it again (`crate::app_users`;
//! founder-rulings.md#identity-agent-permission, 2026-12-22). No `Debug` of this module shows the token, its signature, its subject or
//! its nonce (design.md section 10).
//!
//! The signatures are checked by the workspace's own verification algorithms (rustls's, from the Graviola provider the sealer's TLS
//! already uses), each named by its public key's and its signature's algorithm identifiers; no new library.

mod admitting;
pub mod algorithm;
pub mod audience;
pub mod claims;
mod der;
mod dialing;
pub mod discovery;
pub mod documents;
pub mod header;
mod holding;
pub mod https;
pub mod id_token;
mod id_token_reading;
pub mod issuer;
pub mod issuer_key;
mod issuer_keys;
pub mod jwk;
mod jwk_key;
pub mod kept_key;
pub mod key_sets;
mod named;
mod nonce;
pub mod public;
pub mod signed_in;
pub mod token_key;
pub mod trusted;
mod trusting;
pub mod unfetched;
mod verifier;
mod verifying;

pub use algorithm::Algorithm;
pub use audience::Audience;
pub use claims::Claims;
pub use documents::Documents;
pub use header::Header;
pub use https::Https;
pub use id_token::IdToken;
pub use issuer::Issuer;
pub use issuer_key::IssuerKey;
pub use issuer_keys::issuer_keys;
pub use jwk::Jwk;
pub use kept_key::KeptKey;
pub use key_sets::KeySets;
pub use nonce::nonce_of;
pub use public::Public;
pub use signed_in::SignedIn;
pub use token_key::TokenKey;
pub use trusted::Trusted;
