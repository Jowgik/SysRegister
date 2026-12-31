//! What a type written as bytes gives.

use super::take::Take;
use crate::refusal::Refusal;

/// A type as the bytes that hold it: `put` writes it and `take` reads back exactly what it wrote. Each type's `Part` is in the crate
/// of the type, so no crate above writes the bytes of a type below it; `Refusal` is the type's own crate's refusal, which passes the
/// codec's refusal up whole.
pub trait Part: Sized {
    /// The refusal of a malformed body of the type: its crate's own.
    type Refusal: From<Refusal>;

    /// The type's bytes, appended to `put`.
    fn put(&self, put: &mut Vec<u8>);

    /// The value the front of `take` holds; `take` then holds what follows. The one reader of the type, whoever the bytes are from:
    /// `T` is their source, which names its own refusal of a malformed part.
    ///
    /// # Errors
    /// The codec's refusal of a malformed body, passed up whole, or the type's own refusal of what the bytes hold.
    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Self::Refusal>;
}
