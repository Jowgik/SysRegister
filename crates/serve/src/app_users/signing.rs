//! The acts the usher signs.

use super::usher::Usher;
use base::id::{self, Uuid};
use contract::place::Place;
use contract::refusal::Refusal;
use engine::command::{Command, Starting};
use node::link::Named;
use trigger::key::{OriginKey, PublicKey};

impl Usher {
    /// An act of the usher's own on its wall, for `reason`, with nothing in it yet.
    fn command(&self, reason: &str) -> Result<Command, Refusal> {
        let key = OriginKey::new(|named| self.ids.named(named), self.seed.as_slice())?;
        let signer = Place::new(self.wall, self.ids.clone(), id::issue()).signer(key, id::issue())?;
        Ok(Command::new(signer, String::from(reason), Vec::new())?)
    }

    /// The act that starts a user's agent.
    pub(super) fn starts(&self, user: Starting) -> Result<Command, Refusal> {
        Ok(self.command("an app user signs in for the first time")?.starting(user))
    }

    /// The act that joins the user's agent `user` to the role `role`.
    pub(super) fn joins(&self, user: Uuid, role: Uuid) -> Result<Command, Refusal> {
        Ok(self.command("an app user joins a role of the token key")?.joining(&Named::Unit(user), &Named::Node(role)))
    }

    /// The act that begins the user's key `device`.
    pub(super) fn begins(&self, device: PublicKey) -> Result<Command, Refusal> {
        Ok(self.command("an app user's device key begins")?.beginning_key(device))
    }
}
