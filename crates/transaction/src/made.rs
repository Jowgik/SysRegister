//! The making of a transaction.

use crate::body::Body;
use crate::changes::Changes;
use crate::header::Header;
use crate::outcome::{Cause, Outcome};
use crate::refusal::Refusal;
use crate::transaction_unit::Transaction;
use crate::trigged::Trigged;
use base::fact::Facts;
use base::id::Uuid;
use record::path::Path;
use record::start::Under;
use std::marker::PhantomData;

impl<C: Cause> Transaction<C> {
    fn made(body: Body<C>, paths: Vec<Path>, facts: Facts) -> Result<Self, Refusal> {
        let facts = facts.in_order()?;
        let leaf = Self::leaf_of(&body, &paths, &facts)?;
        Ok(Self { header: Header { body, leaf, mark: PhantomData }, paths, facts })
    }

    /// An applied transaction under a proven trigger: the wall is the trigger's, the paths are
    /// numbered from 1 and balanced per measure, its facts each checked against its declaration. It is realized under `under`, the
    /// kind and version of it: a transaction with no kind is not a program (design.md section 4: "every unit has a kind"). Its
    /// paths and facts come in `changes`, which holds the act's ceilings and rule 1 (`Changes::of`), so an act over a ceiling or
    /// one that changes nothing has no applied transaction. A refused transaction (`refused`) is recorded whatever the act stated,
    /// and one read back (`stored`, `assemble`) was held when it was written.
    ///
    /// # Errors
    /// `ReasonBlank`; `FactAttributeRepeated`; a refusal of the abstract unit when the leaf cannot be made.
    pub fn applied(by: &Trigged, id: Uuid, reason: &str, time: i64, under: Under, changes: Changes) -> Result<Self, Refusal> {
        let body = Body::of(by, id, reason, time, under, Outcome::Applied)?;
        let (paths, facts) = changes.into_parts();
        Self::made(body, paths, facts)
    }

    /// A refused transaction under a proven trigger: it takes no moves, so it moves nothing. Its facts describe it.
    ///
    /// # Errors
    /// `ReasonBlank`; `FactAttributeRepeated`; a refusal of the abstract unit when the leaf cannot be made.
    pub fn refused(by: &Trigged, id: Uuid, reason: &str, time: i64, under: Under, cause: C, facts: Facts) -> Result<Self, Refusal> {
        Self::made(Body::of(by, id, reason, time, under, Outcome::Refused(cause))?, Vec::new(), facts)
    }
}
