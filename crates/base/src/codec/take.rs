//! The reading of a body's parts from its bytes.

use crate::id::{self, Uuid};
use crate::refusal::Refusal;

/// Reading a body's parts from the rest of its bytes, each read shortening the slice from the front.
pub trait Take<'a> {
    /// The next `width` bytes.
    ///
    /// # Errors
    /// `BodyMalformed` when fewer are left.
    fn next(&mut self, width: usize) -> Result<&'a [u8], Refusal>;

    /// The next bytes, as their count says.
    ///
    /// # Errors
    /// `BodyMalformed` when the body is cut short.
    fn bytes(&mut self) -> Result<&'a [u8], Refusal> {
        let count = self.count()?;
        self.next(count)
    }

    /// The next name.
    ///
    /// # Errors
    /// `BodyMalformed` when the body is cut short or the name is not UTF-8.
    fn text(&mut self) -> Result<&'a str, Refusal> {
        std::str::from_utf8(self.bytes()?).map_err(|_not_utf8| Refusal::BodyMalformed)
    }

    /// The next whole number.
    ///
    /// # Errors
    /// `BodyMalformed`.
    fn number(&mut self) -> Result<i64, Refusal> {
        Ok(i64::from_be_bytes(self.fixed::<8>()?))
    }

    /// The next count.
    ///
    /// # Errors
    /// `BodyMalformed`.
    fn count(&mut self) -> Result<usize, Refusal> {
        Ok(usize::from_be_bytes(self.fixed::<8>()?))
    }

    /// The next id.
    ///
    /// # Errors
    /// `BodyMalformed`, or the abstract unit's refusal of the id.
    fn id(&mut self) -> Result<Uuid, Refusal> {
        id::from_bytes(self.fixed::<16>()?)
    }

    /// The next yes (1) or no (0), as `Put::yes_no` wrote it.
    ///
    /// # Errors
    /// `BodyMalformed` for any other byte: a flag is never read as a no because it is not a yes.
    fn yes_no(&mut self) -> Result<bool, Refusal> {
        let [byte] = self.fixed::<1>()?;
        match byte {
            0 => Ok(false),
            1 => Ok(true),
            2..=u8::MAX => Err(Refusal::BodyMalformed),
        }
    }

    /// The next `N` bytes, as an array.
    ///
    /// # Errors
    /// `BodyMalformed` when fewer are left.
    fn fixed<const N: usize>(&mut self) -> Result<[u8; N], Refusal> {
        <[u8; N]>::try_from(self.next(N)?).map_err(|_width| Refusal::BodyMalformed)
    }

    /// The body is read to its end.
    ///
    /// # Errors
    /// `BodyMalformed` when something is left.
    fn end(&self) -> Result<(), Refusal>;

    /// Whether the body is read to its end: the one test of a trailer that may be absent (a kind's rules).
    fn ended(&self) -> bool;
}

impl<'a> Take<'a> for &'a [u8] {
    fn next(&mut self, width: usize) -> Result<&'a [u8], Refusal> {
        let (taken, rest) = self.split_at_checked(width).ok_or(Refusal::BodyMalformed)?;
        *self = rest;
        Ok(taken)
    }

    fn end(&self) -> Result<(), Refusal> {
        if self.is_empty() { Ok(()) } else { Err(Refusal::BodyMalformed) }
    }

    fn ended(&self) -> bool {
        self.is_empty()
    }
}
