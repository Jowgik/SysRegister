//! A made key as the reply shows it, once.

use super::made::Made;
use super::secret::Secret;
use base::id::Uuid;
use contract::refusal::Refusal;
use serde_json::{Value, json};

impl Made {
    /// The key as the reply shows it, once: its id, its actor's name, reason, developer, tag and role, its environment and its
    /// secret on `project`.
    pub(crate) fn shown(self, project: Uuid) -> Result<Value, Refusal> {
        let technical = self.target.environment().key_name(self.half.key)?;
        let key = self.half.key;
        let secret = Secret::of(self.seed, project, self.half.origin, key);
        Ok(json!({
            "key": key.to_string(),
            "name": self.meta.name(),
            "key_name": technical,
            "reason": self.meta.reason(),
            "developer": self.meta.ordered_by().to_string(),
            "tag": self.meta.tag().word(),
            "role": self.meta.role().word(),
            "environment": self.target.word(),
            "secret": secret.shown().as_str(),
        }))
    }
}
