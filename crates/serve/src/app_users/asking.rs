//! The reading of a sign-in from its request.

use super::sign_in_ask::SignInAsk;
use crate::Parsed;
use contract::refusal::Refusal;
use contract::token::{SignIn, SignInBody};
use hyper::header::HeaderValue;

impl SignInAsk {
    /// The sign-in a body holds, of no page yet.
    ///
    /// # Errors
    /// As `SignIn::parse`.
    pub(crate) fn of(body: SignInBody) -> Result<Self, Refusal> {
        Ok(Self { sign_in: SignIn::of(body)?, origin: None })
    }
}

impl Parsed {
    /// The request as it came from the page `origin` names: a sign-in holds it, and no other request reads it. A header that is not text
    /// names no page.
    pub(crate) fn on_page(mut self, origin: Option<&HeaderValue>) -> Self {
        if let (Self::SignIn { ask, .. }, Some(Ok(page))) = (&mut self, origin.map(HeaderValue::to_str)) {
            ask.origin = Some(String::from(page));
        }
        self
    }
}
