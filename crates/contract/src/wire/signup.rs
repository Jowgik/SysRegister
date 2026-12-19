//! Is a developer's start, read.

pub mod body;
pub mod ids;
mod parsing;

use crate::wire::signup::ids::Ids;

/// `POST /v1/platform/developer`, parsed: the account, the organization's name and whose ids the start is made under.
#[derive(Debug)]
pub struct Signup {
    /// The developer's account at the portal.
    account: String,
    /// The organization's name.
    organization: String,
    /// Whose ids.
    ids: Ids,
}

impl Signup {
    /// The developer's account at the portal.
    #[must_use]
    pub fn account(&self) -> &str {
        &self.account
    }

    /// The organization's name.
    #[must_use]
    pub fn organization(&self) -> &str {
        &self.organization
    }

    /// Whose ids the start is made under.
    #[must_use]
    pub fn ids(&self) -> Ids {
        self.ids.clone()
    }
}
