//! The scene each check stands on: an engine on a database of its own (`support::project::engine_on`), and a wall that is its own
//! project, founded as the platform wall is founded (`Platform::found`: a fresh operator, its kinds taken into force by its own moves),
//! holding the probe's two kinds (`serve::platform_records`).

use base::id::{self, Uuid};
use contract::founding::Founder;
use contract::place::{KeyIds, Place};
use engine::command::Command;
use engine::outcome::{Applied, Outcome};
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use serve::platform_records::RecordKinds;
use std::sync::Arc;
use trigger::key::OriginKey;

/// A refusal or a failure as the text a check returns.
pub(crate) fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

/// A secret of 32 bytes from two issued ids.
pub(crate) fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// An engine on a database of its own, under the tests' key service.
///
/// # Errors
/// As `support::project::engine_on`.
pub(crate) async fn engine() -> Result<Walls, String> {
    let keys: Arc<dyn engine::keys::KeyService> = engine::keys::empty();
    support::project::engine_on(&keys).await
}

/// One wall of the probe: its writer, the ids its acts are signed under, its operator's seed and its kinds.
pub(crate) struct Wall {
    pub(crate) writer: Writer,
    pub(crate) place: Place,
    pub(crate) seed: Vec<u8>,
    pub(crate) kinds: RecordKinds,
}

impl Wall {
    /// A wall founded on `walls` by a fresh operator, the two kinds taken into force by its own moves.
    ///
    /// # Errors
    /// Any refusal of the founding or of a move, shown.
    pub(crate) async fn founded(walls: &Walls) -> Result<Self, String> {
        let foundation = walls.foundation(Clock::System).await.map_err(shown)?;
        let wall = foundation.wall();
        let founder = Founder::of(wall).map_err(shown)?;
        let place = Place::new(wall, KeyIds::new(id::issue(), id::issue(), founder.agent()), id::issue());
        let seed = secret();
        let key = OriginKey::new(|named| place.key().named(named), &seed).map_err(shown)?;
        let public = key.public();
        let declarations = RecordKinds::declarations().map_err(shown)?;
        let founding = founder.command(place.signer(key, id::issue()).map_err(shown)?, "founds the probe's wall", &declarations).map_err(shown)?;
        let (writer, outcome) = walls.found(foundation, public, founding).await.map_err(shown)?;
        let _founded = applied(outcome, "the founding")?;
        let kinds = RecordKinds::of(wall).map_err(shown)?;
        let founded = Self { writer, place, seed, kinds };
        for (reason, carried) in founded.kinds.moves(wall).map_err(shown)? {
            let mut command = founded.command(reason)?;
            for fact in carried.facts().map_err(shown)? {
                command = command.action_stating(fact);
            }
            let _moved = applied(founded.writer.apply(command).await.map_err(shown)?, reason)?;
        }
        Ok(founded)
    }

    /// The wall's id.
    pub(crate) fn id(&self) -> Uuid {
        self.place.wall()
    }

    /// A command of the operator, for `reason`.
    ///
    /// # Errors
    /// The refusal of the key or the reason, shown.
    pub(crate) fn command(&self, reason: &str) -> Result<Command, String> {
        self.signed_with(&self.seed, reason)
    }

    /// A command under the operator's ids signed with `seed`, which may not be the operator's.
    ///
    /// # Errors
    /// As `command`.
    pub(crate) fn signed_with(&self, seed: &[u8], reason: &str) -> Result<Command, String> {
        let key = OriginKey::new(|named| self.place.key().named(named), seed).map_err(shown)?;
        Command::new(self.place.signer(key, id::issue()).map_err(shown)?, String::from(reason), Vec::new()).map_err(shown)
    }
}

/// The outcome must be applied: what it applied.
///
/// # Errors
/// Any other outcome, named with `what`.
pub(crate) fn applied(outcome: Outcome, what: &str) -> Result<Applied, String> {
    match outcome {
        Outcome::Applied(done) => Ok(done),
        Outcome::Refused(done) => Err(format!("{what}: want applied, got refused {} ({:?})", done.cause().code(), done.cause())),
        Outcome::Repeated(done) => Err(format!("{what}: want applied, got a repeat of {:?}", done.cause())),
        Outcome::Unproven(refusal) => Err(format!("{what}: want applied, got unproven {refusal:?}")),
    }
}

/// The outcome must be a refusal recorded with the code `code`, first or as a repeat: the transaction that records it, or the first
/// refusal's for a repeat.
///
/// # Errors
/// Any other outcome or code, named with `what`.
pub(crate) fn refused(outcome: Outcome, code: &str, what: &str) -> Result<Uuid, String> {
    match outcome {
        Outcome::Refused(done) if done.cause().code() == code => Ok(done.transaction()),
        Outcome::Repeated(done) if done.cause().code() == code => Ok(done.first()),
        Outcome::Refused(done) => Err(format!("{what}: want {code}, got refused {} ({:?})", done.cause().code(), done.cause())),
        Outcome::Repeated(done) => Err(format!("{what}: want {code}, got a repeat of {:?}", done.cause())),
        Outcome::Applied(done) => Err(format!("{what}: want {code}, got applied {}", done.transaction())),
        Outcome::Unproven(refusal) => Err(format!("{what}: want {code}, got unproven {refusal:?}")),
    }
}
