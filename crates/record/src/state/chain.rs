//! The one formula of a version in its chain.

use super::before::Before;
use super::changes::Changes;
use super::last::Last;
use super::version_row::VersionRow;
use crate::refusal::Refusal;
use crate::version;
use base::leaf::{Domain, Field};
use base::mark::Lent;
use base::time::{Last as TimeLast, Stamp};
use std::marker::PhantomData;

impl Last {
    /// The version `changes` make at `time` after this last version: the unit's first when it has none.
    pub(super) fn made_after<M, C>(&self, changes: &Changes<C>, time: i64) -> Result<VersionRow<M>, Refusal> {
        match self {
            Self::Never => VersionRow::made(Before::<Lent>::First, changes, time),
            Self::Was(was) => VersionRow::made(Before::After(&was.row()), changes, time),
        }
    }
}

impl<M> VersionRow<M> {
    pub(super) fn made<B, C>(before: Before<'_, B>, changes: &Changes<C>, time: i64) -> Result<Self, Refusal> {
        let (wall, unit, tx) = (changes.wall, changes.unit, changes.tx);
        let (version, previous) = match before {
            Before::First => (version::FIRST, Field::Absent),
            Before::After(was) => {
                if was.wall != wall || was.unit != unit {
                    return Err(Refusal::VersionOfAnotherUnit);
                }
                match TimeLast::was(was.time)?.admit(time)? {
                    Stamp::Taken(_admitted) => {}
                    Stamp::WentBack(_last) => return Err(base::refusal::Refusal::ClockWentBack.into()),
                }
                (version::next(was.version)?, Field::Leaf(was.leaf))
            }
        };
        let [unit_field, under_name, under_version, mod_class, mod_body] = changes.under.identity(unit, version);
        let mut fields = vec![previous, unit_field, under_name, under_version, mod_class, mod_body, Field::Int(version), Field::Id(tx), Field::Time(time)];
        for change in &changes.changes {
            fields.extend(change.fields());
        }
        let leaf = Domain::Record.leaf(&fields)?;
        Ok(Self { wall, unit, version, tx, time, leaf, mark: PhantomData })
    }
}
