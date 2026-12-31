//! A naming built unit by unit, or from its arguments whole.

use crate::grant::naming::Naming;
use action::operation::Operation;
use base::id::Uuid;
use unit::operations::Arguments;

impl Naming {
    /// The call also hands in the existing unit `unit` as the argument of the unit parameter `parameter` (founder, 2026-11-19: "an
    /// operation may declare a unit parameter typed by a unit kind; the caller hands an existing unit's id as a call argument"). The id is
    /// held in the call and in its stored command and is never a fact; the writer checks it (`Content::expanded`, the plan).
    #[must_use]
    pub fn with_unit(mut self, parameter: &str, unit: Uuid) -> Self {
        self.arguments = self.arguments.with_unit(parameter, unit);
        self
    }

    /// The call of the kind `kind`, its trigger signed under `grant`, giving `arguments` whole, its lists among them (ADR 0018: "a typed
    /// list of caller-stated items"): each is held in the call, in its hash and in its stored command.
    #[must_use]
    pub const fn giving(kind: unit::Pinned, grant: Operation, arguments: Arguments) -> Self {
        Self { kind, grant, arguments }
    }
}
