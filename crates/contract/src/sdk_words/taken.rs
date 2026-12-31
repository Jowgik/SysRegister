//! Asks a type of the definitions file which words it takes. The answer is the list serde's derived reading holds of the type's own
//! cases, handed back when the type is given a word it does not take: so the words have one owner, the type, and no list of them is
//! written beside it.

use serde::de::value::{MapDeserializer, StrDeserializer};
use serde::de::{DeserializeOwned, IntoDeserializer};
use std::fmt::{Display, Formatter};
use std::io::Error;

/// The word no type of the file takes: a case and a field have a name of one character or more.
const NO_WORD: &str = "";

/// What a type's reading answers when it refuses.
#[derive(Debug)]
pub enum Heard {
    /// The words the type takes.
    Words(&'static [&'static str]),
    /// A refusal that names no list.
    Other(String),
}

impl Display for Heard {
    fn fmt(&self, out: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Words(words) => write!(out, "the words taken are {}", words.join(", ")),
            Self::Other(why) => out.write_str(why),
        }
    }
}

impl std::error::Error for Heard {}

impl serde::de::Error for Heard {
    fn custom<T: Display>(why: T) -> Self {
        Self::Other(why.to_string())
    }

    fn unknown_variant(_given: &str, taken: &'static [&'static str]) -> Self {
        Self::Words(taken)
    }

    fn unknown_field(_given: &str, taken: &'static [&'static str]) -> Self {
        Self::Words(taken)
    }
}

/// The words of a refusal, or the failure that it named none.
fn listed<T>(heard: Result<T, Heard>) -> Result<&'static [&'static str], Error> {
    match heard {
        Ok(_read) => Err(Error::other("a type of the definitions file took a word that is none of its own")),
        Err(Heard::Words(words)) => Ok(words),
        Err(Heard::Other(why)) => Err(Error::other(why)),
    }
}

/// The words of a type the file writes as one word.
pub(super) fn words<T: DeserializeOwned>() -> Result<&'static [&'static str], Error> {
    let given: StrDeserializer<'_, Heard> = NO_WORD.into_deserializer();
    listed(T::deserialize(given))
}

/// The words of a type the file writes as an object whose `tag` names its case.
pub(super) fn tags<T: DeserializeOwned>(tag: &str) -> Result<&'static [&'static str], Error> {
    listed(T::deserialize(MapDeserializer::new([(tag, NO_WORD)].into_iter())))
}

/// The names of the parts the case `word` takes, of a type the file writes as an object whose `tag` names its case.
pub(super) fn parts<T: DeserializeOwned>(tag: &str, word: &str) -> Result<&'static [&'static str], Error> {
    listed(T::deserialize(MapDeserializer::new([(tag, word), (NO_WORD, NO_WORD)].into_iter())))
}

/// The value the type reads from `word`.
pub(super) fn read<T: DeserializeOwned>(word: &str) -> Result<T, Error> {
    let given: StrDeserializer<'_, Heard> = word.into_deserializer();
    T::deserialize(given).map_err(Error::other)
}
