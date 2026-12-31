//! A held key as the routes show it.

use super::key_bodies::KeyAnswer;
use crate::deploy::Target;
use contract::refusal::Refusal;
use trigger::key::{HeldKey, KeyEnd};

impl KeyAnswer {
    /// The key `held` of `target` as a wall's rows hold it.
    pub(super) fn of(target: &Target, held: &HeldKey) -> Result<Self, Refusal> {
        let meta = held.meta();
        Ok(Self {
            key: held.id().to_string(),
            name: meta.map(|each| each.name().to_owned()),
            key_name: target.environment().key_name(held.id())?,
            reason: meta.map(|each| each.reason().to_owned()),
            developer: meta.map(|each| each.ordered_by().to_string()),
            tag: meta.map(|each| each.tag().word().to_owned()),
            role: meta.map(|each| each.role().word().to_owned()),
            environment: String::from(target.word()),
            began: held.validity().start(),
            ended: match held.validity().end() {
                KeyEnd::Open => None,
                KeyEnd::Ended(at) => Some(at),
            },
        })
    }
}
