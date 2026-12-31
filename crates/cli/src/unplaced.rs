//! Why a key signs on no wall asked for.

use serve::deploy::Target;
use std::fmt;

/// A key with no place on the wall it is to sign on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unplaced {
    /// The key file holds no place for the wall: the key was not founded, begun or placed on it.
    KeyFile,
    /// The secret key's environment has no wall founded yet, as the front's place answer says.
    NotFounded(Target),
}

impl fmt::Display for Unplaced {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KeyFile => f.write_str("the key is not placed on this wall: found the wall with it, begin it there, or place it"),
            Self::NotFounded(target) => write!(f, "the project's {} environment is not made yet: wait until the console shows the project running, then deploy again", target.word()),
        }
    }
}
