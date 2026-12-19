//! The start of an invited developer, read from its body.

use super::invited_bodies::InvitedBody;
use base::id;
use contract::refusal::Refusal;
use contract::wire::{self, Issue};

/// An invited developer's start, parsed: the account, and whose id the developer is started under.
#[derive(Debug)]
pub struct Invitation {
    pub(super) account: String,
    pub(super) developer: Issue,
}

impl Invitation {
    /// The start a body holds.
    ///
    /// # Errors
    /// `BodyNotJson`; the abstract unit's refusal of an id.
    pub fn parse(body: &[u8]) -> Result<Self, Refusal> {
        let parsed: InvitedBody = wire::json(body)?;
        let developer = match &parsed.developer {
            None => Issue::Here,
            Some(carried) => Issue::Carried(id::parse(carried)?),
        };
        Ok(Self { account: parsed.account, developer })
    }
}
