//! The acts the keeper signs.

use super::seat::Seat;
use super::whole::Keeper;
use crate::keys::Half;
use base::id::{self, Uuid};
use contract::founding::Founder;
use contract::refusal::Refusal;
use contract::state::{self, STATE};
use engine::command::Command;
use engine::kind_rules::carried::Carried;
use trigger::key::{OriginKey, PublicKey};

/// The founding act of a wall the keeper founds (`Keeper::founds`).
#[derive(Debug)]
pub struct FoundingAct {
    /// The act.
    pub(super) command: Command,
    /// The wall's first key, the keeper's public half.
    pub(super) first: PublicKey,
}

impl Keeper {
    /// The keeper's key on the wall and under the ids of `seat`.
    fn key(&self, seat: &Seat) -> Result<OriginKey, Refusal> {
        Ok(OriginKey::new(|named| seat.ids.named(named), self.seed.as_slice())?)
    }

    /// The founding act of the wall of `seat`, and the keeper's public half, its first key.
    pub(super) fn founds(&self, seat: &Seat, founder: Founder) -> Result<FoundingAct, Refusal> {
        let signer = seat.place().signer(self.key(seat)?, id::issue())?;
        Ok(FoundingAct { command: founder.command(signer, "founds the wall", &[state::declared(STATE)?])?, first: self.key(seat)?.public() })
    }

    /// The act that begins the developer's key `half` on the wall of `seat`.
    pub(super) fn begins(&self, seat: &Seat, half: Half) -> Result<Command, Refusal> {
        let signer = seat.place().signer(self.key(seat)?,id::issue())?;
        let meta = half.meta();
        let public = half.on()?;
        let command = Command::new(signer, String::from("begins the developer's key"), Vec::new())?;
        Ok(match meta {
            Some(meta) => command.beginning_key_named(public, meta),
            None => command.beginning_key(public),
        })
    }

    /// The one act that ends each of `keys`, in their order, on the wall of `seat`, for `reason`.
    pub(super) fn ends(&self, seat: &Seat, reason: &str, keys: &[Uuid]) -> Result<Command, Refusal> {
        let signer = seat.place().signer(self.key(seat)?,id::issue())?;
        let mut command = Command::new(signer, String::from(reason), Vec::new())?;
        for key in keys {
            command = command.ending_key(*key);
        }
        Ok(command)
    }
}

impl Keeper {
    /// The act of the wall of `seat` that carries the version `carried`, signed by the keeper: the administration's rollback, on the project
    /// wall its declaration and on an environment's wall its move.
    pub(crate) fn carries(&self, seat: &Seat, reason: &str, carried: &Carried) -> Result<Command, Refusal> {
        let signer = seat.place().signer(self.key(seat)?, id::issue())?;
        let mut command = Command::new(signer, String::from(reason), Vec::new())?;
        for fact in carried.facts()? {
            command = command.action_stating(fact);
        }
        Ok(command)
    }
}
