//! One act the developer is to sign next.

use super::act::Act;
use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::wire::Kind;
use contract::wire_types;

wire_types! {
    /// One act the developer is to sign next: declare facts, declare a kind version in the project, move the wall to it, deprecate a kind
    /// the file no longer holds, or keep a deprecated one the file holds again. The parts a step does not use are empty (`kind` and
    /// `body`), 0 (`version`, `class`) or none (`attributes`).
    StepAnswer {
        act: String => Kind::Text("declare_facts, declare_kind or move; deprecate or keep for a caller that says it signs them"),
        wall: String => Kind::Id,
        project: String => Kind::Id,
        reason: String => Kind::Text("the reason the act is signed with"),
        attributes: Vec<String> => Kind::IdList("an attribute or a measure a declare_facts declares"),
        kind: String => Kind::Text("the kind a declare_kind or a move carries, or a deprecate or a keep names"),
        version: i64 => Kind::Integer("the version of the kind a declare_kind or a move carries"),
        class: i64 => Kind::Integer("the number of the kind's class"),
        body: String => Kind::Base64("the kind version's body as its class's codec writes it"),
        declaring: String => Kind::Base64("the project's sealed declaring act of the version, which a move carries; empty for the other steps"),
    }
}

impl StepAnswer {
    /// The act the step asks for.
    ///
    /// # Errors
    /// `StepUnknown` for an act no step has.
    pub fn act(&self) -> Result<Act, Refusal> {
        Act::of(&self.act)
    }

    /// The wall the step's act is for.
    ///
    /// # Errors
    /// The abstract unit's refusal of the id.
    pub fn wall(&self) -> Result<Uuid, Refusal> {
        Ok(id::parse(&self.wall)?)
    }

    /// The kind a `declare_kind` carries, a move moves to, or a `deprecate` or a `keep` names; empty for `declare_facts`.
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The version of the kind a `declare_kind` carries or a move moves to; 0 for `declare_facts`.
    #[must_use]
    pub const fn version(&self) -> i64 {
        self.version
    }

    /// The kind's body as its class's codec wrote it, base64; empty for `declare_facts`.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }
}
