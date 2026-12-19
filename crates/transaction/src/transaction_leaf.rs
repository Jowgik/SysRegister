//! The leaf of a transaction.

use crate::body::Body;
use crate::outcome::Cause;
use crate::refusal::Refusal;
use crate::transaction_unit::Transaction;
use base::fact::Fact;
use base::leaf::{Domain, Field};
use record::path::Path;
use record::refusal::Refusal as RecordRefusal;

impl<C: Cause, M> Transaction<C, M> {
    /// The one formula of the transaction's leaf: every field of the body in a fixed order, the count of paths, every
    /// path's fields in line order, the count of facts, then every fact's fields in attribute order.
    pub(crate) fn leaf_of(body: &Body<C>, paths: &[Path], facts: &[Fact]) -> Result<[u8; 32], Refusal> {
        let count = i64::try_from(paths.len()).map_err(|_beyond| RecordRefusal::CountOverflow)?;
        let mut fields = body.fields();
        fields.push(Field::Int(count));
        for path in paths {
            fields.extend(path.fields());
        }
        let count = i64::try_from(facts.len()).map_err(|_beyond| RecordRefusal::CountOverflow)?;
        fields.push(Field::Int(count));
        for fact in facts {
            fields.extend(fact.fields());
        }
        Ok(Domain::Transaction.leaf(&fields)?)
    }
}
