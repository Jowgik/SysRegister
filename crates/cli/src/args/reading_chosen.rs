//! Reads the flags that may be left out. The arguments are text, so the map's answer for a flag is the one place its absence is read,
//! matched once into its case here.

use crate::Failure;
use crate::args::chosen::{CONSOLE, ConsoleNamed, FRONT_VARIABLE, FrontNamed, SECRET_VARIABLE, SecretFrom, Stated};
use crate::args::flag::Flag;
use crate::args::reading::Reading;
use crate::http::unanswered::Served;
use crate::http::{Address, Front, Under};
use base::id;
use std::collections::BTreeMap;

impl Reading for SecretFrom {
    fn read(values: &mut BTreeMap<Flag, String>, flag: &Flag) -> Result<Self, Failure> {
        match values.remove(flag) {
            Some(path) => Ok(Self::File(path)),
            None => Ok(Self::Variable),
        }
    }

    fn usage(flag: &Flag) -> String {
        format!(" [{}, or the key in {SECRET_VARIABLE}]", flag.shown())
    }
}

impl Reading for FrontNamed {
    fn read(values: &mut BTreeMap<Flag, String>, flag: &Flag) -> Result<Self, Failure> {
        match values.remove(flag) {
            Some(url) => Ok(Self::At(Front::at(&url)?)),
            None => Ok(Self::Variable),
        }
    }

    fn usage(flag: &Flag) -> String {
        format!(" [{}, or the address in {FRONT_VARIABLE}]", flag.shown())
    }
}

impl Reading for ConsoleNamed {
    fn read(values: &mut BTreeMap<Flag, String>, flag: &Flag) -> Result<Self, Failure> {
        match values.remove(flag) {
            Some(url) => Ok(Self::At(Address::parse(&url, Served::Console)?)),
            None => Ok(Self::Jowgiks),
        }
    }

    fn usage(flag: &Flag) -> String {
        format!(" [{}, or {CONSOLE}]", flag.shown())
    }
}

impl Reading for Stated {
    fn read(values: &mut BTreeMap<Flag, String>, flag: &Flag) -> Result<Self, Failure> {
        match values.remove(flag) {
            Some(text) => Ok(Self::Text(text)),
            None => Ok(Self::Unstated),
        }
    }

    fn usage(flag: &Flag) -> String {
        format!(" [{}]", flag.shown())
    }
}

impl Reading for Under {
    fn read(values: &mut BTreeMap<Flag, String>, flag: &Flag) -> Result<Self, Failure> {
        match values.remove(flag) {
            Some(product) => Ok(Self::Product(id::parse(&product).map_err(Failure::refused)?)),
            None => Ok(Self::Alone),
        }
    }

    fn usage(flag: &Flag) -> String {
        format!(" [{}]", flag.shown())
    }
}
