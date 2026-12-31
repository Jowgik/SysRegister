//! The trigger atom in the definitions file (ADR 0005 section 5; founder, 2026-11-19: "yes. one trigger kind. record it"; design.md
//! section 4: the trigger kind "describes the trigger unit itself, its origin, signed or caused, and its facts"). A trigger kind is
//! written by its name, its origin and the facts a trigger of it states. The origin is one of three, each its own shape, matched whole
//! with no catch-all arm: signed (a key signs, E1), scheduled (a unit kind and a due time, and what each firing calls) or reacting (a
//! unit kind whose changes cause a firing, and what each firing calls). The kind holds no state, no steps and no access: the body is
//! `unit::triggers::Trigger`, made through that unit's own doors, so each part is held to the same checks as the same part made in
//! Rust.
//!
//! What the file does not state: a version. A call names its Operation kind by name only (the file "holds its kinds by name"); a
//! version is made by the declaring act, and deploy pins the call to the version it declares or holds (`Pinned`). A fact is named
//! once in the project, where it is declared, and a trigger kind lists it by name: it declares none of its own, so no fact has a
//! second definition (SSOT); a name the project does not declare is refused.
//!
//! The judging of the effect is the engine's: when a caused kind is declared, `Timed::declared_under` holds the call to the kinds the
//! wall holds (JG1415 to JG1421), so a refused effect refuses the act that declares its cause.
//!
//! This file is the index, and holds the list of troubles with their codes and words, which scripts/docs/facts.py reads here.

pub mod failed;
pub mod made;
mod making;
pub mod standing;
pub mod trigger_file;

pub use failed::Failed;
pub use made::Made;
pub use standing::Standing;
pub use trigger_file::{CallFile, DueFile, OriginFile, SourceFile, TriggerFactFile, TriggerFile};

use crate::definitions::Fault;
use engine::words::{Said, Words};
use unit::refusal::Refusal as KindRefusal;

/// What went wrong in a trigger kind, each cause its own case with its own code (JG1593).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    /// A call names an Operation kind that no version of is declared or held: deploy has nothing to pin the call to.
    OperationNotPinned,
    /// A definitions fault passed whole: a fact name unknown or malformed.
    Definitions(Fault),
    /// The kind unit refused the body: its own refusal, passed whole.
    Kind(KindRefusal),
}

base::coded! {
    Trouble passes [Definitions = 1, Kind = 2]
    OperationNotPinned = base::Code::TriggerOperationNotPinned,
}

impl Trouble {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::OperationNotPinned => Said::Own(Words::new("A trigger's call names an operation kind that no version declares or holds.", "Declare the operation kind in the definitions file, or name one the project holds.")),
            Self::Definitions(passed) => passed.words(),
            Self::Kind(passed) => passed.words(),
        }
    }
}
