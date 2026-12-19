//! A kind version read back, of whichever class its class number names.

use crate::refusal::Refusal;
use crate::shelf::class::Class;
use crate::shelf::version::Version;

/// A kind version read back from what an act declared, of whichever class its class number names: the one door by which the engine
/// reads a version back (`Version::stored` is this crate's alone), so no caller picks a body type for a class number it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stored {
    /// An agent kind version.
    Agent(Version<crate::agent::Agent>),
    /// An entity kind version.
    Entity(Version<crate::records::Entity>),
    /// A membership kind version.
    Membership(Version<crate::membership::Membership>),
    /// An operation kind version.
    Operation(Version<crate::operations::Operation>),
    /// A transaction kind version.
    Transaction(Version<crate::transactions::Transaction>),
    /// A trigger kind version.
    Trigger(Version<crate::triggers::Trigger>),
}

impl Stored {
    /// The version of the class numbered `class`, its name, version and body bytes as an act declared them.
    ///
    /// # Errors
    /// `ClassUnknown` for a number no class has, the version's refusal, or the body's.
    pub fn of(class: i64, name: &str, version: i64, body: &[u8]) -> Result<Self, Refusal> {
        match Class::from_number(class)? {
            Class::Agent => Version::stored(class, name, version, body).map(Self::Agent),
            Class::Entity => Version::stored(class, name, version, body).map(Self::Entity),
            Class::Membership => Version::stored(class, name, version, body).map(Self::Membership),
            Class::Operation => Version::stored(class, name, version, body).map(Self::Operation),
            Class::Transaction => Version::stored(class, name, version, body).map(Self::Transaction),
            Class::Trigger => Version::stored(class, name, version, body).map(Self::Trigger),
        }
    }
}
