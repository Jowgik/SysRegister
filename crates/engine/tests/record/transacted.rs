//! The transaction a version is made by. A version takes its time and its transaction from the transaction's header (option
//! D: "calls take the unit, never a bare id"), so a record check that makes a version makes its transaction first, under a
//! trigger proven at the same time.

use base::id::{self, Uuid};
use base::leaf::{Domain, Field};
use base::time;
use trigger::claim::{Claim, Named};
use trigger::key::{HeldKey, KeyEnd, KeyNamed, OriginKey};
use transaction::Transaction;
pub(crate) use fixture::outcome::{shown};

/// The applied transaction `tx` of `wall` at `time`, moving nothing.
pub(crate) fn by(wall: Uuid, tx: Uuid, time: i64) -> Result<Transaction<engine::cause::Cause, base::mark::Lent>, String> {
    let (origin, agent) = (id::issue(), id::issue());
    let signing = OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => agent }, &[7; 32]).map_err(shown)?;
    let payload = Domain::Action.leaf(&[Field::Text("a version".into())]).map_err(shown)?;
    let claim = Claim::new(&signing, |named| match named { Named::Wall => wall, Named::Id | Named::Action => id::issue(), Named::Agent => agent }, payload, trigger::claim::Custom::Absent).map_err(shown)?;
    let received = claim.sign(&signing).map_err(shown)?;
    let trigger = received.verify(&fixture::keys::keys(wall, &[HeldKey::new(signing.public(), time::parse(0).map_err(shown)?, KeyEnd::Open).map_err(shown)?]).map_err(shown)?, time, base::fact::Facts::None).map_err(shown)?;
    Transaction::<engine::cause::Cause, _>::applied(transaction::Trigged::by(&trigger), tx, "a version", time, record::start::Under::of("Transaction", 1).map_err(|r| format!("{r:?}"))?, transaction::changes::Changes::of(Vec::new(), base::fact::Facts::None, record::effect::Effect::Changes, transaction::changes::Asked::none()).map_err(shown)?).map_err(shown)
}
