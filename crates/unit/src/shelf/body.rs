//! What every class of kind holds.

use crate::refusal::Refusal;
use crate::shelf::class::Class;
use base::codec::Take;

/// What every class of kind holds: its body, written and read back by the one codec, and the class it is.
pub trait Body: Sized + Clone + PartialEq + std::fmt::Debug {
    /// The class of the kind this body is.
    const CLASS: Class;

    /// The body encoded as bytes (`codec::Put`).
    fn put(&self, out: &mut Vec<u8>);

    /// The body read back from its bytes (`codec::Take`), the store's or a caller's: `T` is their source.
    ///
    /// # Errors
    /// The source's refusal of a malformed body for bytes that are not a body, or the refusal of the body they make.
    fn get<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal>;

    /// Whether an act could realize the kind: what it describes fits what one act holds (`transaction::ceiling`) and its parts
    /// can all hold together. A kind that no act could realize is refused when it is declared, never when a unit meets it.
    ///
    /// # Errors
    /// `Unsatisfiable`, or the more particular refusal of the kind.
    fn satisfiable(&self) -> Result<(), Refusal>;
}
