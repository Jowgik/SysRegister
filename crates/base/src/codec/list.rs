//! The bytes of a list of parts.

use super::part::Part;
use super::put::Put;
use super::take::Take;

/// A list: its count, then each part.
impl<P: Part> Part for Vec<P> {
    type Refusal = P::Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.count(self.len());
        for part in self {
            part.put(put);
        }
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Self::Refusal> {
        take.each(P::take)
    }
}
