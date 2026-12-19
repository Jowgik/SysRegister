//! Is the answer that shows a wall's signed head.

use crate::wire::Kind;
use crate::wire_types;

wire_types! {
    /// `GET /v1/walls/{wall}/heads/{number}`: the head of the block of one commit, with the sealer's signature of it.
    HeadAnswer {
        wall: String => Kind::Id,
        number: i64 => Kind::Integer("the commit's number in the wall, from 1"),
        head: String => Kind::Base64("the head of the commit's block, 32 bytes"),
        signature: String => Kind::Base64("the Ed25519 signature over the wall, the number and the head, 64 bytes"),
    }
}
