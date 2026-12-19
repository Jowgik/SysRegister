//! What a listed act says of its version.

use crate::deploy::Act as Step;
use engine::kind_rules::carried::Act as CarriedAct;
use engine::recorded::Carriage;

/// What a listed act says of its version.
#[derive(Debug)]
pub enum Carrying {
    /// The act declares or moves to this version of this kind.
    Read {
        /// Declare or move.
        step: Step,
        /// The kind's name.
        kind: String,
        /// The kind's version.
        version: i64,
    },
    /// The act states the act number of a carried version and the version does not read back: it is listed, refused with the code its
    /// transaction records, its `carried` left out, never guessed.
    Unread,
}

impl Carrying {
    /// What the stored act carries, or none for an act that is no act of a deploy.
    #[must_use]
    pub fn of(carriage: Carriage) -> Option<Self> {
        match carriage {
            // An act that states no carried version is no act of a deploy; a written body the parse refused whole made no action, so it
            // stated no version either: each stands in `GET /v1/walls/{wall}/acts` with its own outcome.
            Carriage::Plain | Carriage::Unparsed(_) => None,
            Carriage::Carried(restored) => {
                let step = match restored.act() {
                    CarriedAct::Declared => Step::DeclareKind,
                    CarriedAct::Moved => Step::Move,
                };
                Some(Self::Read { step, kind: String::from(restored.row().name()), version: restored.row().version() })
            }
            Carriage::Unread(_rule) => Some(Self::Unread),
        }
    }
}
