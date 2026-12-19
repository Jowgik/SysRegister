//! What the decider waited for and got.

use super::done::Done;

/// What the decider waited for and got.
#[derive(Debug)]
pub enum Woken {
    Done(Option<Done>),
    Command(Option<crate::writer::Envelope>),
}
