//! A step of a kind's end on the wire.

use crate::kind_rules::ending::{EndStep, KindEnd};
use serde::Deserialize;

/// A step of a kind's end the act takes: the kind's name and the step.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindEndBody {
    kind: String,
    step: EndStepBody,
}

/// Which step: the kind is deprecated, ends at this time in microseconds, or is in force again.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EndStepBody {
    Deprecated,
    EndsAt(i64),
    Kept,
}

impl KindEndBody {
    /// The step as the engine holds it.
    pub(super) fn end(&self) -> KindEnd {
        KindEnd::of(
            &self.kind,
            match self.step {
                EndStepBody::Deprecated => EndStep::Deprecated,
                EndStepBody::EndsAt(at) => EndStep::EndsAt(at),
                EndStepBody::Kept => EndStep::Kept,
            },
        )
    }
}
