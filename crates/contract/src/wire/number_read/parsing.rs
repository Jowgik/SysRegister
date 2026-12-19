//! Reads a signed read that names a number from its request.

use crate::refusal::Refusal;
use crate::wire::asked::Asked;
use crate::wire::body::json;
use crate::wire::number_read::NumberRead;
use crate::wire::proof::ProofBody;
use crate::wire::read::Read;
use base::id::Uuid;

impl NumberRead {
    /// The read of `GET /v1/walls/{wall}/heads/{number}`: the proof in the `jowgik-proof` header, over the wall and the number.
    ///
    /// # Errors
    /// `NumberNotWhole` for text that is not a whole number from 1; as `Read::facts` for the proof.
    pub fn heads(header: &[u8], wall: Uuid, number: &str) -> Result<Self, Refusal> {
        let number: i64 = number.parse().map_err(|_unwhole| Refusal::NumberNotWhole)?;
        if number < 1 {
            return Err(Refusal::NumberNotWhole);
        }
        let parsed: ProofBody = json(header)?;
        let received = parsed.received(wall, Asked::Heads.numbered(wall, number)?)?;
        Ok(Self { number, read: Read { target: wall, received } })
    }
}
