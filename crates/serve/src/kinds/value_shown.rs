//! The value an entity kind declares, as the route shows it.

use super::answers::ValueAnswer;
use super::words::permit_word;
use base::id::Uuid;
use unit::records::Valued;

impl ValueAnswer {
    /// The value an entity declares, none for an entity that declares none.
    pub(super) fn of(valued: &Valued) -> Option<Self> {
        match valued {
            Valued::Undeclared => None,
            Valued::Declared { measures, sides } => Some(Self { measures: measures.iter().map(Uuid::to_string).collect(), owe: String::from(permit_word(sides.owe())), hold: String::from(permit_word(sides.hold())) }),
        }
    }
}
