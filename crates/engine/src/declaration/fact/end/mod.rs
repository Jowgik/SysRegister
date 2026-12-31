//! An end of a fact declaration as its stored row.

mod ending;

use crate::declaration::end::Ending;
use base::id::Uuid;
use base::mark::Lent;
use std::marker::PhantomData;

/// An end of a fact declaration stored: a new row that names the declaration it ends. The declaration's own row is never
/// touched. What it does is written once, by `ended!`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactEndRow<M = Lent> {
    wall: Uuid,
    tx: Uuid,
    line: i64,
    ending: Ending,
    mark: PhantomData<M>,
}
