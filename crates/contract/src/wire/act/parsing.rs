//! Reads an act from its body.

use crate::refusal::Refusal;
use crate::wire::act::Act;
use crate::wire::act::body::ActBody;
use crate::wire::body::json;
use crate::wire::command::command;
use crate::wire::encoding::bytes;
use base::id::Uuid;
use engine::command::{Sent, Unparsed};

impl Act {
    /// The act of `POST /v1/walls/{wall}/acts`; a second factor's proof names `platform`, the platform wall. An act in the developer's
    /// own form is forwarded as it came: the body's bytes and the claim that signs their hash, nothing of the body read here; the
    /// engine's writer proves the claim and parses the body once, in its turn (ADR 0004).
    ///
    /// # Errors
    /// `BodyNotJson` (a first key included too); `NotBase64`; the engine's refusal of the bytes as a command; a proof's refusals.
    pub fn parse(body: &[u8], wall: Uuid, platform: Uuid) -> Result<Self, Refusal> {
        Self::of(json(body)?, wall, platform)
    }

    /// The act of a body read, as `parse` reads one from its bytes.
    ///
    /// # Errors
    /// As `parse`, but for `BodyNotJson`: the body is read.
    pub fn of(body: ActBody, wall: Uuid, platform: Uuid) -> Result<Self, Refusal> {
        match body {
            ActBody::Command(old) => Ok(Self { command: Sent::from(command(&old.command)?), factor: Self::second(old.second_factor, wall, platform)? }),
            ActBody::Body(written) => {
                // The claim signs the hash its sender names; the engine's writer holds that hash to the body's own (`Written::hash`), so a
                // body changed after signing is refused there with `CommandHashMismatch`, and the front reads nothing of the body.
                let signed = <[u8; 32]>::try_from(bytes(&written.hash)?).map_err(|_wrong_length| Refusal::HashNotThirtyTwoBytes)?;
                let bytes = written.body.into_bytes();
                let received = written.proof.received(wall, signed)?;
                Ok(Self { command: Sent::from(Unparsed::new(received, bytes)), factor: Self::second(written.second_factor, wall, platform)? })
            }
        }
    }
}
