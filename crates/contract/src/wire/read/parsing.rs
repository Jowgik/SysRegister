//! Reads a signed read of one id from its request.

use crate::refusal::Refusal;
use crate::wire::asked::Asked;
use crate::wire::body::json;
use crate::wire::proof::ProofBody;
use crate::wire::read::Read;
use crate::wire::read::body::ReadBody;
use base::id::{self, Uuid};

impl Read {
    /// The read of `POST /v1/walls/{wall}/reads`.
    ///
    /// # Errors
    /// `BodyNotJson`, `NotBase64`; the abstract unit's refusal of an id; `ProofNotSixtyFourBytes`.
    pub fn facts(body: &[u8], wall: Uuid) -> Result<Self, Refusal> {
        let parsed: ReadBody = json(body)?;
        let target = id::parse(&parsed.unit)?;
        Ok(Self { target, received: parsed.proof.received(wall, Asked::Facts.hash(target)?)? })
    }

    /// The read of `GET /v1/walls/{wall}/outcomes/{transaction}`: the proof travels in the `jowgik-proof` header, as JSON.
    ///
    /// # Errors
    /// As `facts`.
    pub fn outcome(header: &[u8], wall: Uuid, transaction: &str) -> Result<Self, Refusal> {
        let parsed: ProofBody = json(header)?;
        let target = id::parse(transaction)?;
        Ok(Self { target, received: parsed.received(wall, Asked::Outcome.hash(target)?)? })
    }

    /// The read of `GET /v1/walls/{wall}/replay`: the proof in the `jowgik-proof` header, over the wall itself.
    ///
    /// # Errors
    /// As `facts`.
    pub fn replay(header: &[u8], wall: Uuid) -> Result<Self, Refusal> {
        let parsed: ProofBody = json(header)?;
        Ok(Self { target: wall, received: parsed.received(wall, Asked::Replay.hash(wall)?)? })
    }

    /// The read of `GET /v1/walls/{wall}/nodes/{node}/members`: the proof in the `jowgik-proof` header, over the node.
    ///
    /// # Errors
    /// As `facts`.
    pub fn members(header: &[u8], wall: Uuid, node: &str) -> Result<Self, Refusal> {
        let parsed: ProofBody = json(header)?;
        let target = id::parse(node)?;
        Ok(Self { target, received: parsed.received(wall, Asked::Members.hash(target)?)? })
    }

    /// The read of `GET /v1/walls/{wall}/kinds`: the proof in the `jowgik-proof` header, over the wall itself.
    ///
    /// # Errors
    /// As `facts`.
    pub fn kinds(header: &[u8], wall: Uuid) -> Result<Self, Refusal> {
        let parsed: ProofBody = json(header)?;
        Ok(Self { target: wall, received: parsed.received(wall, Asked::Kinds.hash(wall)?)? })
    }

    /// The read of `GET /v1/walls/{wall}/usage`: the proof in the `jowgik-proof` header, over the wall itself.
    ///
    /// # Errors
    /// As `facts`.
    pub fn usage(header: &[u8], wall: Uuid) -> Result<Self, Refusal> {
        let parsed: ProofBody = json(header)?;
        Ok(Self { target: wall, received: parsed.received(wall, Asked::Usage.hash(wall)?)? })
    }

    /// The read of `GET /v1/walls/{wall}/units/{unit}/versions`: the proof in the `jowgik-proof` header, over the unit.
    ///
    /// # Errors
    /// As `facts`.
    pub fn versions(header: &[u8], wall: Uuid, unit: &str) -> Result<Self, Refusal> {
        let parsed: ProofBody = json(header)?;
        let target = id::parse(unit)?;
        Ok(Self { target, received: parsed.received(wall, Asked::Versions.hash(target)?)? })
    }
}
