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
        let meta = placed.half.meta();
        Ok(Self {
            key: key.to_string(),
            name: meta.as_ref().map(|each| each.name().to_owned()),
            key_name: placed.target.environment().key_name(key)?,
            reason: meta.as_ref().map(|each| each.reason().to_owned()),
            developer: meta.as_ref().map(|each| each.ordered_by().to_string()),
            tag: meta.as_ref().map(|each| each.tag().word().to_owned()),
            role: meta.as_ref().map(|each| each.role().word().to_owned()),
            environment: String::from(placed.target.word()),
            origin: placed.half.origin.to_string(),
            product: placed.product.to_string(),
            project: placed.project.shown(),
            environment_wall: placed.environment.as_ref().map(Home::shown),
        })
    }
}
