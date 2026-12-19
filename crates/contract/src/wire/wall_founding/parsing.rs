//! Reads a wall's founding from its body.

use crate::refusal::Refusal;
use crate::wire::founding::Founding;
use crate::wire::wall_founding::WallFounding;
use crate::wire::wall_founding::body::WallBody;
use crate::wire::wall_founding::signing::Signing;
use base::id;

impl WallFounding {
    /// The wall and the founding a wall body carries, parsed.
    ///
    /// # Errors
    /// `WallKeyHalf` for a body that names its founding command or its first key but not both; as `Founding::parse`.
    pub(in crate::wire) fn of(parsed: &WallBody) -> Result<Self, Refusal> {
        let signing = match (&parsed.command, &parsed.key) {
            (Some(command), Some(key)) => Signing::Developer(Box::new(Founding::of_key(command, key)?)),
            (None, None) => Signing::Front,
            (Some(_command), None) => return Err(Refusal::WallKeyHalf),
            (None, Some(_key)) => return Err(Refusal::WallKeyHalf),
        };
        Ok(Self { wall: id::parse(&parsed.wall)?, signing })
    }
}
