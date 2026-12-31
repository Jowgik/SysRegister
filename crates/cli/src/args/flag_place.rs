//! Reads the place a wall flag opens.

use crate::Failure;
use crate::args::flag::Flag;
use crate::args::reading::Reading;
use base::id::{self, Uuid};
use contract::place::{KeyIds, Place};
use std::collections::BTreeMap;

impl Flag {
    /// The flags of a place whose wall is this flag: the wall, the key's origin, id and agent, and the action.
    pub(super) fn of_place(&self) -> [Self; 5] {
        [self.clone(), Self::Origin, Self::Id, Self::Agent, Self::Action]
    }

    /// The place on `wall`, the value given for this flag: its key's ids and its action read from the rest of its place's flags.
    pub(super) fn place_on(&self, values: &mut BTreeMap<Self, String>, wall: &str) -> Result<Place, Failure> {
        let [_wall, origin, key, agent, action] = self.of_place();
        let wall = id::parse(wall).map_err(Failure::refused)?;
        let ids = KeyIds::new(Uuid::read(values, &origin)?, Uuid::read(values, &key)?, Uuid::read(values, &agent)?);
        Ok(Place::new(wall, ids, Uuid::read(values, &action)?))
    }
}
