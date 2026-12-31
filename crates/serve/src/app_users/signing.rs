//! The acts the usher signs.

use super::step::Step;
use super::usher::Usher;
use crate::token::SignedIn;
use base::fact::FactValue;
use base::id::{self, Uuid};
use contract::place::Place;
use contract::refusal::Refusal;
use engine::command::{Changing, Command, FactAsk, Starting};
use node::link::Named;
use record::fact::Stance;
use trigger::key::{OriginKey, PublicKey};

impl Usher {
    /// An act of the usher's own on its wall, the step `step` of the sign-in `signed`, with nothing in it yet. Its reason names the issuer's
    /// key the sign-in held under, which is read of a `SignedIn` alone, so no act names a key no check used.
    fn command(&self, step: &Step, signed: &SignedIn) -> Result<Command, Refusal> {
        let key = OriginKey::new(|named| self.ids.named(named), self.seed.as_slice())?;
        let place = Place::new(self.wall, self.ids.clone(), id::issue());
        Ok(Command::new(place.signer(key, id::issue())?,step.under(signed.key())?, Vec::new())?)
    }

    /// The act that starts a user's agent for the sign-in `signed`.
    pub(super) fn starts(&self, user: Starting, signed: &SignedIn) -> Result<Command, Refusal> {
        Ok(self.command(&Step::Starts, signed)?.starting(user))
    }

    /// The act that joins the user's agent `user` to the role `role` for the sign-in `signed`.
    pub(super) fn joins(&self, user: Uuid, role: Uuid, signed: &SignedIn) -> Result<Command, Refusal> {
        Ok(self.command(&Step::Joins, signed)?.joining(&Named::Unit(user), &Named::Node(role)))
    }

    /// The act that begins the user's key `device` for the sign-in `signed`. When the token key names a fact for it, the same act states
    /// the ID token on the user's agent, so the key and the token it was given for are both written or neither is; the engine seals the
    /// token as the kind marks it. The token is read of a `SignedIn` alone, which only a check that held makes.
    pub(super) fn begins(&self, device: PublicKey, signed: &SignedIn) -> Result<Command, Refusal> {
        let user = device.agent();
        let begins = self.command(&Step::Begins, signed)?.beginning_key(device);
        match self.terms.token_fact {
            Some(fact) => Ok(begins.changing(Changing::new(user).stating(FactAsk::new(fact, FactValue::text(signed.token())?, Stance::Assert)))),
            None => Ok(begins),
        }
    }
}
