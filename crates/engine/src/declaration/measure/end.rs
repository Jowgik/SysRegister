//! An end of a measure declaration as its stored row.

use crate::declaration::end::Ending;
use base::id::Uuid;
use base::mark::Lent;
use std::marker::PhantomData;

/// An end of a measure declaration stored: a new row that names the declaration it ends. The declaration's row is never
/// touched. What it does is written once, by `ended!`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeasureEndRow<M = Lent> {
    pub(super) wall: Uuid,
    pub(super) tx: Uuid,
    pub(super) line: i64,
    pub(super) ending: Ending,
    pub(super) mark: PhantomData<M>,
}
