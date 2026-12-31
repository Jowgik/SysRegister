//! Reads a place from its flags.

use crate::Failure;
use crate::args::flag::Flag;
use crate::args::placement::Placement;
use crate::args::reading::Reading;
use contract::place::Place;
use std::collections::BTreeMap;

/// A needed place: its wall, its key's ids and its action.
impl Reading for Place {
    fn read(values: &mut BTreeMap<Flag, String>, flag: &Flag) -> Result<Self, Failure> {
        let wall = String::read(values, flag)?;
        flag.place_on(values, &wall)
    }

    fn usage(flag: &Flag) -> String {
        format!(" {}", flag.of_place().iter().map(Flag::shown).collect::<Vec<_>>().join(" "))
    }
}

/// A place given whole or not at all. Its wall flag is taken out once and matched into its case (the arguments are text, so the
/// map's answer is the one place the flag's absence is read): given, every id of the place is read; without it, any of its ids is
/// left over and refused.
impl Reading for Placement {
    fn read(values: &mut BTreeMap<Flag, String>, flag: &Flag) -> Result<Self, Failure> {
        match values.remove(flag) {
            Some(wall) => Ok(Self::On(flag.place_on(values, &wall)?)),
            None => Ok(Self::Unplaced),
        }
    }

    fn usage(flag: &Flag) -> String {
        format!(" [{}]", flag.of_place().iter().map(Flag::shown).collect::<Vec<_>>().join(" "))
    }
}
