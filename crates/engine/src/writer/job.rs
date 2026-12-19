//! The job of several acts (docs/design.md section 6; founder-rulings.md, 2026-11-29: "B. but make sure they keep
//! promise", "ok"): work over one act runs as a job of many acts. A job is never whole across acts: each act is applied
//! whole or refused whole, a refused act is kept as its own recorded outcome, the acts before it stand, and the repair is a
//! new act. The caller sequences a job's acts and the engine holds no job object: `Writer::job` only carries out the sequence
//! the caller gave, one act at a time through the one act path (`Writer::apply`), and stops at the first act that is not
//! applied. A stopped job's prefix stands; the repair is a new act, sent as a job of its own.

use super::Writer;
use crate::command::Sent;
use crate::outcome::Outcome;
use crate::refusal::Refusal;

/// What came of a job of several acts: every act applied whole, or the acts that stood before the first act that did not
/// apply, with that act's own outcome. A stopped job is never whole across its acts: `applied` is the prefix that stands and
/// `stopped` is the act that did not, so no value of it can claim an act after a stop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobOutcome {
    /// Every act of the job applied whole, in the caller's order.
    Whole(Vec<Outcome>),
    /// The act `stopped` was not applied; every act of `applied` before it applied whole and stands, and a repair is a new
    /// act, sent as a job of its own.
    Stopped {
        /// The acts that applied whole before the stopping act, in the caller's order.
        applied: Vec<Outcome>,
        /// The act that did not apply, with its own outcome: refused, repeated, or unproven.
        stopped: Outcome,
    },
}

impl Writer {
    /// Apply `acts` as one job: in the caller's order, each act as its own transaction, and stop at the first act that is
    /// not applied whole. A refused act is kept as its own recorded outcome (founder-rulings.md, 2026-11-29: "B. but make
    /// sure they keep promise"), the acts before it stand, and a repair is a new act, sent as a job of its own
    /// (founder-rulings.md, 2026-11-29: "ok": "the caller sequences a job's acts; the engine holds no job object").
    ///
    /// # Errors
    /// The writer's own failure of an act (`WriterClosed`, `AnswerLost`, or the database's), as `apply` returns it for one
    /// act. The acts before it stand in the record, but no `JobOutcome` is built from a writer that failed.
    pub async fn job<I, C>(&self, acts: I) -> Result<JobOutcome, Refusal>
    where
        I: IntoIterator<Item = C>,
        C: Into<Sent>,
    {
        let mut applied = Vec::new();
        for act in acts {
            match self.apply(act).await? {
                Outcome::Applied(done) => applied.push(Outcome::Applied(done)),
                Outcome::Refused(done) => return Ok(JobOutcome::Stopped { applied, stopped: Outcome::Refused(done) }),
                Outcome::Repeated(done) => return Ok(JobOutcome::Stopped { applied, stopped: Outcome::Repeated(done) }),
                Outcome::Unproven(refusal) => return Ok(JobOutcome::Stopped { applied, stopped: Outcome::Unproven(refusal) }),
            }
        }
        Ok(JobOutcome::Whole(applied))
    }
}
