//! An app user's sign-in and the page it came from.

use contract::token::SignIn;
use std::fmt;

/// An app user's sign-in, not yet proven, and the origin of the page it came from, none when the request named none. The ID token the
/// sign-in holds is in no `Debug` of it.
pub struct SignInAsk {
    pub(super) sign_in: SignIn,
    pub(super) origin: Option<String>,
}

impl fmt::Debug for SignInAsk {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("SignInAsk").field("publishable", &self.sign_in.publishable()).field("origin", &self.origin).finish_non_exhaustive()
    }
}

impl SignInAsk {
    /// The sign-in.
    pub(crate) const fn sign_in(&self) -> &SignIn {
        &self.sign_in
    }
}
