//! The bytes that carry a proof.

use super::proof::Proof;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};

/// A proof as the bytes that carry it: the leaf's place, the tree's size, then the sibling hashes with their count.
impl Part for Proof {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        put.count(self.index);
        put.number(self.size);
        put.count(self.path.len());
        for sibling in &self.path {
            put.extend_from_slice(sibling);
        }
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let (index, size) = (take.count()?, take.number()?);
        let mut path = Vec::new();
        for _sibling in 0..take.count()? {
            path.push(take.fixed::<32>()?);
        }
        Self::parse(index, size, path)
    }
}
