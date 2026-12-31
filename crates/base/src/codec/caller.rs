//! The reading of the bytes a caller sent.

use super::take::Take;
use crate::refusal::Refusal;

/// The bytes a caller sent and how many of them are read: the source of every refusal that answers the caller for its own bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller<'a> {
    bytes: &'a [u8],
    read: usize,
}

impl<'a> Take<'a> for Caller<'a> {
    fn over(bytes: &'a [u8]) -> Self {
        Self { bytes, read: 0 }
    }

    fn named<R>(_stored: R, sent: R) -> R {
        sent
    }

    fn next(&mut self, width: usize) -> Result<&'a [u8], Refusal> {
        let (taken, _left) = self.rest()?.split_at_checked(width).ok_or_else(Self::malformed)?;
        self.read = self.read.checked_add(width).ok_or_else(Self::malformed)?;
        Ok(taken)
    }

    fn rest(&self) -> Result<&'a [u8], Refusal> {
        self.bytes.get(self.read..).ok_or_else(Self::malformed)
    }

    fn ended(&self) -> bool {
        self.read == self.bytes.len()
    }
}
