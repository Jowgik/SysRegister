//! The proving of a sign-in.

use super::sign_in_ask::SignInAsk;
use super::usher::Usher;
use crate::Front;
use crate::token::{IdToken, SignedIn};
use base::id::Uuid;
use contract::refusal::Refusal;

impl Front {
    /// The sign-in `ask` on `wall` proven: its token key is the wall's, the page is one the key allows, the issuer one it trusts, and the ID
    /// token holds under that issuer's keys, for the device's key, now. The page and the issuer are checked before any address is read.
    ///
    /// # Errors
    /// `TokenKeyUnknown`; the refusals of `TokenKey::admits`, `IdToken::read`, `TokenKey::trusted`, `KeySets::of` and `Trusted::verified`.
    pub(crate) async fn signed_in(&self, wall: Uuid, ask: &SignInAsk) -> Result<SignInProved, Refusal> {
        let usher = self.usher_named(wall, ask.sign_in.publishable()).await?;
        let key = usher.terms().key();
        key.admits(ask.origin.as_deref())?;
        let trusted = key.trusted(IdToken::read(ask.sign_in.token())?)?;
        let keys = self.issuers.of(trusted.issuer()).await?;
        let now = i64::try_from(crate::now()?.as_secs()).map_err(|_too_late| Refusal::ClockBeyondRange)?;
        let signed = trusted.verified(&keys, ask.sign_in.public(), now)?;
        Ok(SignInProved { usher, signed })
    }
}

/// A sign-in proven (`Front::signed_in`).
#[derive(Debug)]
pub struct SignInProved {
    /// The usher of the token key it names.
    pub(crate) usher: Usher,
    /// The user its ID token names.
    pub(crate) signed: SignedIn,
}
