//! Reads a signed read that names a kind from its request.

use crate::refusal::Refusal;
use crate::wire::asked::Asked;
use crate::wire::body::json;
use crate::wire::kind_read::KindRead;
use crate::wire::proof::ProofBody;
use crate::wire::read::Read;
use crate::wire::target::kind_query::kind_named;
use crate::wire::target::unescaping::unescaped;
use base::id::Uuid;

impl KindRead {
    /// The read of `GET /v1/walls/{wall}/units?kind={name}`: the proof in the `jowgik-proof` header, over the wall and the name.
    ///
    /// # Errors
    /// `KindUnnamed` for no query, another query or a name that is not percent-encoded text; as `Read::facts` for the proof.
    pub fn units(header: &[u8], wall: Uuid, query: Option<&str>) -> Result<Self, Refusal> {
        let kind = kind_named(query)?;
        let parsed: ProofBody = json(header)?;
        let received = parsed.received(wall, Asked::Units.named(wall, &kind)?)?;
        Ok(Self { kind, read: Read { target: wall, received } })
    }

    /// The read of `GET /v1/walls/{wall}/kinds/{kind}/declaring`: the proof in the `jowgik-proof` header, over the wall and the name the
    /// path's segment holds, percent-encoded.
    ///
    /// # Errors
    /// `KindUnnamed` for a segment that is not percent-encoded text; as `Read::facts` for the proof.
    pub fn declaring(header: &[u8], wall: Uuid, segment: &str) -> Result<Self, Refusal> {
        let kind = unescaped(segment)?;
        let parsed: ProofBody = json(header)?;
        let received = parsed.received(wall, Asked::Declaring.named(wall, &kind)?)?;
        Ok(Self { kind, read: Read { target: wall, received } })
    }
}
