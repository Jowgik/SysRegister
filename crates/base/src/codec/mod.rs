//! The one encoding of the engine's bytes (a kind's body, a stored command, a carried declaring act): a whole number is its 8 bytes big-endian, a count its 8 bytes big-endian, an id its 16 bytes, a yes or no one byte
//! that is 0 or 1, and a name or a fact's bytes a count then the content. Every case a body holds is an enum written by its number
//! (`base::numbered!`) and read back by `from_number`, matched whole; no case is read from text. `Put` writes onto a `Vec<u8>`;
//! `Take` reads from a `&[u8]`, the store's bytes, or from a `Caller`, the bytes a caller sent and how far they are read, and refuses a
//! body that is cut short or holds more than it should under the refusal of its source. Neither wraps a value in a type of
//! its own (ban 17): the encoding is the bytes. Each type that is written is written by its own `Part` in its own crate, so an atom's
//! type has one codec, in the atom, and the engine and the unit read it.

pub mod caller;
mod fact_parts;
mod list;
pub mod part;
pub mod put;
pub mod take;

pub use caller::Caller;
pub use part::Part;
pub use put::Put;
pub use take::Take;
