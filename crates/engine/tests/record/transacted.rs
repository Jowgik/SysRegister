//! The transaction a version is made by. A version takes its time and its transaction from the transaction's header (option
//! D: "calls take the unit, never a bare id"), so a record check that makes a version makes its transaction first, under a
//! trigger proven at the same time.

use base::id::{self, Uuid};
use base::leaf::{Domain, Field};
use base::time;
use trigger::claim::{Claim, Named};
use trigger::key::{HeldKey, KeyEnd, KeyNamed, OriginKey};
use transaction::Transaction;
use support::failure::Failure;

/// The applied transaction `tx` of `wall` at `time`, moving nothing.
pub(crate) fn by(wall: Uuid, tx: Uuid, time: i64) -> Result<Transaction<engine::cause::Cause, base::mark::Lent>, Failure> {
    let (origin, agent) = (id::issue(), id::issue());
    let signing = OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => agent }, &[7; 32])?;
    let payload = Domain::Action.leaf(&[Field::Text("a version".into())])?;
    let claim = Claim::new(&signing, |named| match named { Named::Wall => wall, Named::Id | Named::Action => id::issue(), Named::Agent => agent }, payload, trigger::claim::Custom::Absent)?;
    let received = claim.sign(&signing)?;
    let trigger = received.verify(&fixture::keys::keys(wall, &[HeldKey::new(signing.public(), time::parse(0)?, KeyEnd::Open)?])?, time, base::fact::Facts::None)?;
    Ok(Transaction::<engine::cause::Cause, _>::applied(&transaction::Trigged::by(&trigger), tx, "a version", time, record::start::Under::of("Transaction", 1)?, transaction::changes::Changes::of(Vec::new(), base::fact::Facts::None, record::effect::Effect::Changes, &transaction::changes::Asked::none())?)?)
}
