//! An app user's sign-in and the page it came from.

use contract::token::SignIn;

/// An app user's sign-in, not yet proven, and the origin of the page it came from, none when the request named none.
#[derive(Debug)]
pub struct SignInAsk {
    pub(super) sign_in: SignIn,
    pub(super) origin: Option<String>,
}

impl SignInAsk {
    /// The sign-in.
    pub(crate) const fn sign_in(&self) -> &SignIn {
        &self.sign_in
    }
}
