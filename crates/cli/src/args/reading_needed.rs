//! Reads a value a verb needs from its one flag.

use crate::Failure;
use crate::args::flag::Flag;
use crate::args::reading::Reading;
use base::id::{self, Uuid};
use std::collections::BTreeMap;

/// A needed text.
impl Reading for String {
    fn read(values: &mut BTreeMap<Flag, String>, flag: Flag) -> Result<Self, Failure> {
        values.remove(&flag).ok_or(Failure::Usage)
    }

    fn usage(flag: Flag) -> String {
        format!(" {}", flag.shown())
    }
}

/// A needed id.
impl Reading for Uuid {
    fn read(values: &mut BTreeMap<Flag, String>, flag: Flag) -> Result<Self, Failure> {
        id::parse(&String::read(values, flag)?).map_err(Failure::refused)
    }

    fn usage(flag: Flag) -> String {
        String::usage(flag)
    }
}

/// A needed time in microseconds.
impl Reading for i64 {
    fn read(values: &mut BTreeMap<Flag, String>, flag: Flag) -> Result<Self, Failure> {
        String::read(values, flag)?.parse::<Self>().map_err(|_not_a_number| Failure::Usage)
    }

    fn usage(flag: Flag) -> String {
        String::usage(flag)
    }
}
