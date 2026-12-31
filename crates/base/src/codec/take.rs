//! The reading of a body's parts from its bytes.

use crate::id::{self, Uuid};
use crate::refusal::Refusal;

/// Reading a body's parts from the rest of its bytes, each read moving past what it took. The type that reads is the source of the
/// bytes: a `&[u8]` reads what the store holds, a `Caller` what a caller sent. Bytes a source cannot read are refused under that
/// source's own refusal (`named`), so one fault of a stored row and the same fault of a request are two codes.
pub trait Take<'a>: Sized {
    /// The reader of `bytes`, at their first byte.
    fn over(bytes: &'a [u8]) -> Self;

    /// The refusal of this source, of the two a malformed part has: `stored` when the bytes are the store's, `sent` when a caller sent
    /// them. Every source names its own; there is no default.
    fn named<R>(stored: R, sent: R) -> R;

    /// The next `width` bytes.
    ///
    /// # Errors
    /// The source's refusal of a malformed body when fewer are left.
    fn next(&mut self, width: usize) -> Result<&'a [u8], Refusal>;

    /// The bytes not read yet.
    ///
    /// # Errors
    /// The source's refusal of a malformed body when the reader stands past the end of its bytes.
    fn rest(&self) -> Result<&'a [u8], Refusal>;

    /// Whether the body is read to its end: the one test of a trailer that may be absent (a kind's rules).
    fn ended(&self) -> bool;

    /// The source's refusal of a malformed body: `BodyMalformed` of the store's bytes, `SentBodyMalformed` of a caller's.
    #[must_use]
    fn malformed() -> Refusal {
        Self::named(Refusal::BodyMalformed, Refusal::SentBodyMalformed)
    }

    /// The next bytes, as their count says.
    ///
    /// # Errors
    /// `malformed` when the body is cut short.
    fn bytes(&mut self) -> Result<&'a [u8], Refusal> {
        let count = self.count()?;
        self.next(count)
    }

    /// The next name.
    ///
    /// # Errors
    /// `malformed` when the body is cut short or the name is not UTF-8.
    fn text(&mut self) -> Result<&'a str, Refusal> {
        std::str::from_utf8(self.bytes()?).map_err(|_not_utf8| Self::malformed())
    }

    /// The next whole number.
    ///
    /// # Errors
    /// `malformed`.
    fn number(&mut self) -> Result<i64, Refusal> {
        Ok(i64::from_be_bytes(self.fixed::<8>()?))
    }

    /// The next count.
    ///
    /// # Errors
    /// `malformed`.
    fn count(&mut self) -> Result<usize, Refusal> {
        Ok(usize::from_be_bytes(self.fixed::<8>()?))
    }

    /// The next list: its count, then each part as `read` reads it. The list grows as its parts are read, so the count, a number whoever
    /// wrote the bytes chose, never sizes memory: a count past the parts the body holds is refused at the first part it lacks.
    ///
    /// # Errors
    /// `malformed` when the body is cut short, or the refusal of `read`.
    fn each<P, R: From<Refusal>>(&mut self, mut read: impl FnMut(&mut Self) -> Result<P, R>) -> Result<Vec<P>, R> {
        let mut parts = Vec::new();
        for _each in 0..self.count()? {
            parts.push(read(self)?);
        }
        Ok(parts)
    }

    /// The next id.
    ///
    /// # Errors
    /// `malformed`, or the abstract unit's refusal of the id.
    fn id(&mut self) -> Result<Uuid, Refusal> {
        id::from_bytes(self.fixed::<16>()?)
    }

    /// The next yes (1) or no (0), as `Put::yes_no` wrote it.
    ///
    /// # Errors
    /// `malformed` for any other byte: a flag is never read as a no because it is not a yes.
    fn yes_no(&mut self) -> Result<bool, Refusal> {
        let [byte] = self.fixed::<1>()?;
        match byte {
            0 => Ok(false),
            1 => Ok(true),
            2..=u8::MAX => Err(Self::malformed()),
        }
    }

    /// The next `N` bytes, as an array.
    ///
    /// # Errors
    /// `malformed` when fewer are left.
    fn fixed<const N: usize>(&mut self) -> Result<[u8; N], Refusal> {
        <[u8; N]>::try_from(self.next(N)?).map_err(|_width| Self::malformed())
    }

    /// The body is read to its end.
    ///
    /// # Errors
    /// `malformed` when something is left.
    fn end(&self) -> Result<(), Refusal> {
        if self.ended() { Ok(()) } else { Err(Self::malformed()) }
    }
}

/// The bytes the store holds: what is left to read is the slice itself.
impl<'a> Take<'a> for &'a [u8] {
    fn over(bytes: &'a [u8]) -> Self {
        bytes
    }

    fn named<R>(stored: R, _sent: R) -> R {
        stored
    }

    fn next(&mut self, width: usize) -> Result<&'a [u8], Refusal> {
        let (taken, rest) = self.split_at_checked(width).ok_or_else(Self::malformed)?;
        *self = rest;
        Ok(taken)
    }

    fn rest(&self) -> Result<&'a [u8], Refusal> {
        Ok(*self)
    }

    fn ended(&self) -> bool {
        self.is_empty()
    }
}
