//! Reads a claim's id from its flag.

use crate::Failure;
use crate::args::claimed::Claimed;
use crate::args::flag::Flag;
use crate::args::reading::Reading;
use base::id;
use std::collections::BTreeMap;

/// The claim's id flag, optional. The arguments are text, so the map's answer for the flag is the one place its absence is
/// read, matched once into its case here.
impl Reading for Claimed {
    fn read(values: &mut BTreeMap<Flag, String>, flag: &Flag) -> Result<Self, Failure> {
        match values.remove(flag) {
            Some(text) => Ok(Self::Given(id::parse(&text).map_err(Failure::refused)?)),
            None => Ok(Self::Issued),
        }
    }

    fn usage(flag: &Flag) -> String {
        format!(" [{}]", flag.shown())
    }
}
