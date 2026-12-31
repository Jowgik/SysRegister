//! A product wall's platform administration agent and its key (ADR 0017; founder, 2026-12-21: "then C").

use super::seat::Seat;
use super::whole::Keeper;
use base::id::{self, Uuid};
use contract::place::KeyIds;
use contract::refusal::Refusal;
use contract::secret;
use engine::command::Command;
use std::fmt;
use trigger::claim::Signer;
use trigger::key::{OriginKey, PublicKey};
use zeroize::Zeroizing;

/// A product wall's platform administration agent: the wall, the agent unit Jowgik's administration acts and reads as there, and the
/// seed of its key, kept sealed on the platform wall (`Front::administrator_of`), never made in memory alone. Its seed is in no `Debug`,
/// no reply and no log, and is wiped when it is dropped. The only acts it signs are the beginning of a key on its wall, which the wall's
/// writer admits only while no other agent's key stands (`Applying::administered`), and those of the wall's webhook keys: the declaration
/// of their kind and the start of each (`Front::webhook_keys_begun`; founder, 2026-12-22: "ok.").
pub struct Administrator {
    pub(super) wall: Uuid,
    pub(super) agent: Uuid,
    pub(super) seed: Zeroizing<[u8; secret::BYTES]>,
}

impl fmt::Debug for Administrator {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Administrator").field("wall", &self.wall).field("agent", &self.agent).finish_non_exhaustive()
    }
}

impl Administrator {
    /// The administration agent `agent` of `wall`, its seed `seed` as the platform wall keeps it.
    pub(crate) const fn of(wall: Uuid, agent: Uuid, seed: Zeroizing<[u8; secret::BYTES]>) -> Self {
        Self { wall, agent, seed }
    }

    /// The agent unit.
    pub(crate) const fn agent(&self) -> Uuid {
        self.agent
    }

    /// The seed, for the one act that states it on the platform wall.
    pub(crate) const fn sealed(&self) -> &Zeroizing<[u8; secret::BYTES]> {
        &self.seed
    }

    /// The public half of the agent's key, which its key row on the wall holds.
    ///
    /// # Errors
    /// The trigger unit's refusal of the seed.
    pub(super) fn public_bytes(&self) -> Result<[u8; 32], Refusal> {
        Ok(OriginKey::public_of(self.seed.as_slice())?)
    }

    /// The agent's key under fresh ids, as the act that begins it on the wall names it: its origin and id issued now, its agent the
    /// administration agent.
    ///
    /// # Errors
    /// The trigger unit's refusal of the seed.
    pub(super) fn first_key(&self) -> Result<PublicKey, Refusal> {
        let ids = KeyIds::new(id::issue(), id::issue(), self.agent);
        Ok(OriginKey::new(|named| ids.named(named), self.seed.as_slice())?.public())
    }

    /// This agent as the signer of one act at `seat`.
    ///
    /// # Errors
    /// The trigger unit's refusal of the seed or of the claim.
    pub(super) fn signer(&self, seat: &Seat) -> Result<Signer, Refusal> {
        let own = OriginKey::new(|named| seat.ids.named(named), self.seed.as_slice())?;
        seat.place().signer(own, id::issue())
    }

    /// A command this agent signs at `seat`, for `reason`, carrying nothing yet.
    ///
    /// # Errors
    /// As `signer`; the engine's refusal of the command.
    pub(super) fn signs(&self, seat: &Seat, reason: &str) -> Result<Command, Refusal> {
        Ok(Command::new(self.signer(seat)?, String::from(reason), Vec::new())?)
    }

    /// The act, signed by this agent at `seat`, that begins the new key of `keeper` on the wall under fresh ids, signing as the wall's
    /// first agent `first`: the one key a restore after a delete begins with the administration's key; the keeper begins the developer's
    /// keys after it (ADR 0017:31), and every key the delete ended stays ended (ADR 0011:12).
    ///
    /// # Errors
    /// The trigger unit's refusal of a seed; the engine's of the command.
    pub(super) fn begins_keeper(&self, seat: &Seat, keeper: &Keeper, first: Uuid, ordered: &str) -> Result<Command, Refusal> {
        let ids = KeyIds::new(id::issue(), id::issue(), first);
        let public = OriginKey::new(|named| ids.named(named), keeper.seed.as_slice())?.public();
        Ok(self.signs(seat, &format!("begins the keeper's new key: the product is restored on the order of {ordered}"))?.beginning_key(public))
    }
}
