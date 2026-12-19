//! The ask for the time a command made.

/// The ask for the time a command made before it was sent: its place in the order of asks (`Time::ask`), or none, for a command
/// the writer itself started or one on a replayed wall.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ticket {
    /// Asked, at this place.
    Asked(u64),
    /// Not asked.
    Unasked,
}
