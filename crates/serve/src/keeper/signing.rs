//! The acts the keeper signs.

use super::seat::Seat;
use super::whole::Keeper;
use crate::keys::Half;
use base::id::{self, Uuid};
use contract::founding::Founder;
use contract::refusal::Refusal;
use contract::state::{self, STATE};
use engine::command::Command;
use trigger::key::{OriginKey, PublicKey};

impl Keeper {
    /// The keeper's key on the wall and under the ids of `seat`.
    fn key(&self, seat: &Seat) -> Result<OriginKey, Refusal> {
        Ok(OriginKey::new(|named| seat.ids.named(named), self.seed.as_slice())?)
    }

    /// The founding act of the wall of `seat`, and the keeper's public half, its first key.
    pub(super) fn founds(&self, seat: Seat, founder: Founder) -> Result<(Command, PublicKey), Refusal> {
        let signer = seat.place().signer(self.key(&seat)?, id::issue())?;
        Ok((founder.command(signer, "founds the wall", &[state::declared(STATE)?])?, self.key(&seat)?.public()))
    }

    /// The act that begins the developer's key `half` on the wall of `seat`.
    pub(super) fn begins(&self, seat: Seat, half: Half) -> Result<Command, Refusal> {
        let signer = seat.place().signer(self.key(&seat)?, id::issue())?;
        Ok(Command::new(signer, String::from("begins the developer's key"), Vec::new())?.beginning_key(half.on(seat.agent())?))
    }

    /// The one act that ends each of `keys`, in their order, on the wall of `seat`, for `reason`.
    pub(super) fn ends(&self, seat: Seat, reason: &str, keys: &[Uuid]) -> Result<Command, Refusal> {
        let signer = seat.place().signer(self.key(&seat)?, id::issue())?;
        let mut command = Command::new(signer, String::from(reason), Vec::new())?;
        for key in keys {
            command = command.ending_key(*key);
        }
        Ok(command)
    }
}
