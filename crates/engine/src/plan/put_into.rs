//! The writing of a plan's rows in the order the tables refer to one another.

use crate::plan::whole::Plan;
use crate::refusal::Refusal;
use store::stored::Sink;

impl Plan {
    /// Every row the plan writes beside its act's transaction, which the act writes with its own rows, put in the order the tables
    /// refer to one another: the declarations and their ends and the keys, then the starts, the facts, the holdings and the
    /// versions. Every field is named, with no rest pattern, so a row kind added to the plan does not compile until it is written
    /// here.
    ///
    /// # Errors
    /// The sink's refusal of a row.
    pub(crate) fn put_into<K: Sink<Refusal = Refusal>>(&self, sink: &mut K) -> Result<(), Refusal> {
        let Self { transaction: _written_by_the_act, starts, facts, holdings, versions, held: _the_versions_rows_written_as_versions, declared, keyed, linked: _written_by_the_act_too } = self;
        let (fact_declarations, measures, fact_ends, measure_ends) = declared.parts();
        for row in fact_declarations {
            sink.put(row)?;
        }
        for row in measures {
            sink.put(row)?;
        }
        for row in fact_ends {
            sink.put(row)?;
        }
        for row in measure_ends {
            sink.put(row)?;
        }
        keyed.put_into(sink)?;
        for row in starts {
            sink.put(row)?;
        }
        for row in facts {
            sink.put(row)?;
        }
        for row in holdings {
            sink.put(row)?;
        }
        for row in versions {
            sink.put(row)?;
        }
        Ok(())
    }
}
