//! Publishing (founder-rulings.md#hash-and-seal: the head is kept where whoever can write the records cannot reach it;
//! design.md E5: heads signed by a separate sealer and anchored outside). A publication is what the verifier compares a chain
//! with: a wall's number and head. The write side of where heads are kept is `sealer::store::HeadStore`, in a crate the engine
//! does not depend on. A `Published` has one way to be made, `head::SignedHead::published`, which checks the sealer's
//! signature: no unsigned head, from a block or from raw values, is one.

use crate::head::Head;
use base::id::Uuid;

/// A head put out of the database's reach: the wall, the commit's number in it, and the block's head.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Published {
    wall: Uuid,
    sequence: i64,
    head: [u8; 32],
}

impl Published {
    /// The publication of a head whose signature the sealer's key checked.
    pub(crate) const fn proven(head: &Head) -> Self {
        Self { wall: head.wall(), sequence: head.sequence(), head: head.head() }
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The commit's number in the wall.
    #[must_use]
    pub const fn sequence(&self) -> i64 {
        self.sequence
    }

    /// The head.
    #[must_use]
    pub const fn head(&self) -> [u8; 32] {
        self.head
    }
}

/// What a wall has published: nothing yet, or its latest head. "No head published" is a case, never an absence of a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Publication {
    /// No head of the wall was published.
    Nothing,
    /// The highest number published for the wall, with its head.
    Latest(Published),
}
