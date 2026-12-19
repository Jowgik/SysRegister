//! Where a new key is placed.

use contract::place::Place;

/// Where a new key is placed: on the wall whose ids were given, or on none yet.
#[derive(Debug, Clone)]
pub enum Placement {
    /// On this place.
    On(Place),
    /// On no wall: its agent is named per wall at its founding.
    Unplaced,
}
