//! A made key as the reply shows it, once.

use super::made::Made;
use super::secret::Secret;
use base::id::Uuid;
use contract::refusal::Refusal;
use serde_json::{Value, json};

impl Made {
    /// The key as the reply shows it, once: its id, its name, its environment and its secret on `project`.
    pub(crate) fn shown(self, project: Uuid) -> Result<Value, Refusal> {
        let name = self.target.environment().key_name(self.half.key)?;
        let key = self.half.key;
        let secret = Secret::of(self.seed, project, self.half.origin, key);
        Ok(json!({"key": key.to_string(), "name": name, "environment": self.target.word(), "secret": secret.shown().as_str()}))
    }

    /// The key as the reply shows it when it is a browser's: the same fields, its text under `publishable`, which no wall holds.
    pub(super) fn shown_publishable(self, project: Uuid) -> Result<Value, Refusal> {
        let name = self.target.environment().key_name(self.half.key)?;
        let key = self.half.key;
        let held = Secret::publishable_of(self.seed, project, self.half.origin, key);
        Ok(json!({"key": key.to_string(), "name": name, "environment": self.target.word(), "publishable": held.shown().as_str()}))
    }
}
