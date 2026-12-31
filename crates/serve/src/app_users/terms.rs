//! What a token key was asked for with.

use crate::token::TokenKey;
use base::id::Uuid;
use contract::token::AppUsersBody;

/// What a token key was asked for with: the key a sign-in is checked against, the developer's agent kind a user is started under with the
/// two facts their start states, the fact that keeps each device's ID token, none for a token key that keeps none, and every role a first
/// sign-in joins. Made by `Terms::of` alone, from the contract's own form.
#[derive(Debug)]
pub struct Terms {
    pub(super) settings: AppUsersBody,
    pub(super) key: TokenKey,
    pub(super) issuer_fact: Uuid,
    pub(super) subject_fact: Uuid,
    pub(super) token_fact: Option<Uuid>,
    pub(super) roles: Vec<Uuid>,
}

impl Terms {
    /// The key a sign-in is checked against.
    pub(crate) const fn key(&self) -> &TokenKey {
        &self.key
    }
}
