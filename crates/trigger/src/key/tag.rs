//! What a key's actor is: a predefined tag the developer may extend.

use super::predefined::predefined;

/// The longest text of a key's tag, role, name or reason, in bytes.
pub const META_LONGEST: usize = 255;

predefined! {
    /// What the actor of a secret key is (founder, 2026-12-29: "don't let a closed set. devs will decide. we will give a
    /// predefined list which devs can extend (person, agent, background work, service)"). A predefined tag is one of the words
    /// listed here; any other non-blank text is a developer's own tag, recorded in the key's begin act.
    pub enum Tag missing KeyTagMissing {
        /// A person.
        Person = "person",
        /// An AI or software agent.
        Agent = "agent",
        /// Background work.
        BackgroundWork = "background work",
        /// A service.
        Service = "service",
    }
}
