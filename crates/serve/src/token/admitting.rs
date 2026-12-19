//! The check of a page's origin.

use super::token_key::TokenKey;
use contract::refusal::Refusal;

impl TokenKey {
    /// The page's origin, admitted when the key allows it.
    ///
    /// # Errors
    /// `OriginMissing` when the request carries none; `OriginNotAllowed` when the key does not list it.
    pub fn admits(&self, origin: Option<&str>) -> Result<(), Refusal> {
        let origin = origin.ok_or(Refusal::OriginMissing)?;
        if self.origins.iter().any(|allowed| allowed == origin) {
            return Ok(());
        }
        Err(Refusal::OriginNotAllowed)
    }
}
