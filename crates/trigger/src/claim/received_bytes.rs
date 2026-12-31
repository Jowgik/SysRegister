//! A delivered claim's form in a stored command's bytes.

use super::custom::Custom;
use super::named::Named;
use super::received::Received;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};

/// A claim delivered with its proof, as a stored command holds it: the wall, the claim's id, the origin, the agent and the action,
/// the payload's 32 bytes, the custom key, then the proof's key and its 64 bytes.
impl Part for Received {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        let claim = &self.claim;
        put.id(claim.wall());
        put.id(claim.id());
        put.id(claim.origin());
        put.id(claim.agent());
        put.id(claim.action());
        put.extend_from_slice(&claim.payload());
        claim.custom().put(put);
        put.id(self.proof.key());
        put.extend_from_slice(self.proof.signature());
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let (wall, id, origin, agent, action) = (take.id()?, take.id()?, take.id()?, take.id()?, take.id()?);
        let payload = take.fixed::<32>()?;
        let custom = Custom::take(take)?;
        let (key, signature) = (take.id()?, take.fixed::<64>()?);
        let named = |name: Named| match name {
            Named::Wall => wall,
            Named::Id => id,
            Named::Agent => agent,
            Named::Action => action,
        };
        Self::restored(origin, named, payload, custom, key, &signature)
    }
}
