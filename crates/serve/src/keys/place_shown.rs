//! A placed key as the place route shows it.

use super::answers::{HomeAnswer, PlaceAnswer};
use super::home::Home;
use super::placed::Placed;
use base::id::Uuid;
use contract::refusal::Refusal;

impl Home {
    fn shown(&self) -> HomeAnswer {
        HomeAnswer { wall: self.wall.to_string(), agent: self.agent.to_string() }
    }
}

impl PlaceAnswer {
    /// Where `placed` signs.
    pub(super) fn of(key: Uuid, placed: &Placed) -> Result<Self, Refusal> {
        Ok(Self {
            key: key.to_string(),
            name: placed.target.environment().key_name(key)?,
            environment: String::from(placed.target.word()),
            origin: placed.half.origin.to_string(),
            project: placed.project.shown(),
            environment_wall: placed.environment.as_ref().map(Home::shown),
        })
    }
}
