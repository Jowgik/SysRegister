//! Shared by the node checks: a row read back from the cells a unit wrote, so a stored row can be tampered with.

use base::id::{self, Uuid};
use base::leaf::{Domain, Field};
use base::time;
use trigger::claim::{Claim, Named, Received};
use trigger::key::{HeldKey, KeyEnd, KeyNamed, KeySet, OriginKey};
use trigger::Proven;
use action::refusal::Refusal as ActionRefusal;
use transaction::Transaction;
use support::failure::Failure;

/// A trigger of `wall` proven at `micros`: the one way to a trigger, a signed claim proven under its origin's key. A node is
/// begun only by its act, and an act only by its trigger (option D), so a test begins every node from one.
pub(crate) fn proven(wall: Uuid, micros: i64) -> Result<Proven, Failure> {
    Ok(signed(wall, micros)?.proven()?)
}

/// A claim of `wall` signed once by its origin, with the keys that prove it and the time it is proven at. A proven claim has
/// one owner, the act it begins (it is not `Clone`), so a check that begins several acts of one trigger proves the claim
/// again for each (`proven`), each time the same proven claim.
pub(crate) struct Signed {
    received: Received,
    keys: KeySet,
    at: i64,
}

impl Signed {
    /// The claim proven at its time.
    pub(crate) fn proven(&self) -> Result<Proven, ActionRefusal> {
        Ok(self.received.clone().verify(&self.keys, self.at, base::fact::Facts::None)?)
    }
}

/// A claim of `wall` signed by a new origin, proven at `micros`.
pub(crate) fn signed(wall: Uuid, micros: i64) -> Result<Signed, Failure> {
    let (origin, agent) = (id::issue(), id::issue());
    let signing = OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => agent }, &[7; 32])?;
    let payload = Domain::Action.leaf(&[Field::Text("an act".into())])?;
    let claim = Claim::new(&signing, |named| match named { Named::Wall => wall, Named::Id | Named::Action => id::issue(), Named::Agent => agent }, payload, trigger::claim::Custom::Absent)?;
    let received = claim.sign(&signing)?;
    Ok(Signed { received, keys: fixture::keys::keys(wall, &[HeldKey::new(signing.public(), time::parse(0)?, KeyEnd::Open)?])?, at: time::parse(micros)? })
}

/// An applied transaction of `trigger` at `micros` that moves nothing, its id `id`.
pub(crate) fn applied(trigger: &Proven, id: Uuid, micros: i64) -> Result<Transaction<engine::cause::Cause, base::mark::Lent>, Failure> {
    Ok(Transaction::<engine::cause::Cause, _>::applied(&transaction::Trigged::by(trigger), id, "a round", time::parse(micros)?, record::start::Under::of("Transaction", 1)?, transaction::changes::Changes::of(Vec::new(), base::fact::Facts::None, record::effect::Effect::Changes, &transaction::changes::Asked::none())?)?)
}

// A row of cells read back by column name, the way the engine hands a stored row to `Stored::read`: a cell stated absent reads as
// absent whatever kind it states.
pub(crate) use support::row::{Loose, Row};
