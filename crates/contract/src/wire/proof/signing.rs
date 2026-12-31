//! Signs a platform request.

use crate::place::{KeyIds, Place};
use crate::refusal::Refusal;
use crate::wire::platform_hash::request_hash;
use crate::wire::proof::ProofBody;
use base::id::{self, Uuid};
use serde_json::Value;
use trigger::claim::{Claim, Custom};
use trigger::key::OriginKey;

impl ProofBody {
    /// The `jowgik-proof` header a client sends with a platform request, the one maker beside its one parser (`platform`): the claim of
    /// `key` on the platform wall `platform`, its agent `agent`, under `action`, its own id issued now, over the request's hash
    /// (`request_hash`), signed, written by `shown`.
    ///
    /// # Errors
    /// As `claimed`.
    pub fn signed(key: &OriginKey, platform: Uuid, agent: Uuid, action: Uuid, method: &str, target: &str, body: &[u8]) -> Result<Value, Refusal> {
        let place = Place::new(platform, KeyIds::new(key.origin(), key.id(), agent), action);
        Self::claimed(key, &place, id::issue(), method, target, body)
    }

    /// `signed` with the claim's id `claim` given, so the same request and id sign the same bytes (Ed25519 reads no time): the claim of
    /// `key` on `place` over `request_hash(method, target, body)`, signed, written by `shown`.
    ///
    /// # Errors
    /// The abstract unit's refusal of the hash; the trigger unit's refusal of the claim or of its signature (`KeyOfAnotherOrigin`).
    pub fn claimed(key: &OriginKey, place: &Place, claim: Uuid, method: &str, target: &str, body: &[u8]) -> Result<Value, Refusal> {
        let received = Claim::new(key, |name| place.named(claim, &name), request_hash(method, target, body)?, Custom::Absent)?.sign(key)?;
        Ok(Self::shown(&received))
    }
}
