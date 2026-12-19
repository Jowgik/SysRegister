//! Collects the flags given.

use crate::Failure;
use crate::args::flag::Flag;
use std::collections::BTreeMap;

/// The flags given, each once, by the flag it names.
pub(super) fn flags(rest: &[&str]) -> Result<BTreeMap<Flag, String>, Failure> {
    let mut values = BTreeMap::new();
    for pair in rest.chunks(2) {
        let (flag, value) = Flag::of(pair)?;
        if values.insert(flag, value.to_owned()).is_some() {
            return Err(Failure::Usage);
        }
    }
    Ok(values)
}
