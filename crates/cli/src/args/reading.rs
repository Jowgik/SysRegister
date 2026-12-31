//! What a value read from a flag states.

use crate::Failure;
use crate::args::flag::Flag;
use std::collections::BTreeMap;

/// How a value is read from the flags given (each read flag taken out, so a flag left over is one the verb does not take), and
/// how the usage shows it. Each value type is read one way, so a field's type names its reading.
pub(crate) trait Reading: Sized {
    /// The value read from `flag`, taken out of `values`.
    fn read(values: &mut BTreeMap<Flag, String>, flag: &Flag) -> Result<Self, Failure>;

    /// How the usage shows the field read from `flag`.
    fn usage(flag: &Flag) -> String;
}
