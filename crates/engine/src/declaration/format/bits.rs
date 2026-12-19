//! The bits a format is stored by.

use super::classes::of;
use super::every_bit::every_bit;
use crate::declaration::fact::class::Class;
use crate::declaration::refusal::FactRefusal as Refusal;
use std::collections::BTreeSet;

/// The format the stored or encoded bits name (`bits`): each set bit read as its class by the class's own number
/// (`Class::from_number`). The one reader of the bits, at the store's and the codec's border.
///
/// # Errors
/// `LimitsMissing` for no class; `LimitOutOfType` for a bit no class has.
pub(crate) fn parse(bits: i64) -> Result<BTreeSet<Class>, Refusal> {
    of(every_bit().filter(|bit| bits & bit != 0).map(Class::from_number).collect::<Result<Vec<Class>, Refusal>>()?)
}

/// The bits the format is stored by: the bit of each of its classes.
#[must_use]
pub fn bits(format: &BTreeSet<Class>) -> i64 {
    format.iter().fold(0, |all, class| all | class.bit())
}
