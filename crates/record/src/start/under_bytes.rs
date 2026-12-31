//! The bytes of what a unit is realized under.

use super::modded::Modded;
use super::modding::{Modding, ModdingCase};
use super::pinned::Pinned;
use super::under::Under;
use crate::refusal::Refusal;
use base::codec::{Part, Put, Take};

/// What a unit is realized under as the bytes that hold it: the kind at its version (`Pinned`), the case of its mod, then for a mod
/// its class and its body.
impl Part for Under {
    type Refusal = Refusal;

    fn put(&self, put: &mut Vec<u8>) {
        self.pinned.put(put);
        put.number(self.modding.number());
        match &self.modding {
            Modding::Unmodded => {}
            Modding::Modded(modded) => {
                put.number(modded.class);
                put.bytes(&modded.body);
            }
        }
    }

    fn take<'a, T: Take<'a>>(take: &mut T) -> Result<Self, Refusal> {
        let pinned = Pinned::take(take)?;
        let modding = match ModdingCase::from_number(take.number()?)? {
            ModdingCase::Unmodded => Modding::Unmodded,
            ModdingCase::Modded => Modding::Modded(Modded::of(take.number()?, take.bytes()?)?),
        };
        Ok(Self { pinned, modding })
    }
}
