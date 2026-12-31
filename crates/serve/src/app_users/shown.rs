//! A token key as the contract shows it.

use super::terms::Terms;
use super::usher::Usher;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use contract::refusal::Refusal;
use contract::token::TokenKeyAnswer;
use trigger::key::KeyNamed;

impl Usher {
    /// The token key and the public half of its usher, whose key stands on the wall when `standing` says so: no secret is in it.
    ///
    /// # Errors
    /// The trigger unit's refusal of the seed; the refusals of reading the terms back.
    pub(super) fn shown(&self, standing: bool) -> Result<TokenKeyAnswer, Refusal> {
        let publishable = self.terms.key.publishable();
        Ok(TokenKeyAnswer {
            publishable: publishable.to_string(),
            settings: Terms::read(&self.terms.written()?, publishable)?.settings,
            agent: self.ids.named(&KeyNamed::Agent).to_string(),
            origin: self.ids.named(&KeyNamed::Origin).to_string(),
            key: self.ids.named(&KeyNamed::Id).to_string(),
            public: STANDARD.encode(self.public()?),
            standing,
        })
    }
}
