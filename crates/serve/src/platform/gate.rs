//! The read of the platform wall's id for the host's gate.

use super::among::Among;
use super::attributes::OPERATOR_SECRET;
use super::wall::Platform;
use engine::refusal::Refusal as EngineRefusal;
use engine::walls::Walls;

impl Platform {
    /// The platform wall as the live database `live` holds it, read with no writer by the same rule as the front's start (`Among::of`):
    /// for the host's gate, which proves a paused product's portal request before it wakes the front. When the front would serve, the
    /// two agree: a wall the gate reads as unreadable the front cannot open either, so a wall the gate picks before the front's would
    /// make the front refuse to start.
    ///
    /// # Errors
    /// The engine's refusals of the read (`Walls::holding`).
    pub async fn wall_in(live: &Walls) -> Result<Among<()>, EngineRefusal> {
        Ok(match Among::of(live.holding(OPERATOR_SECRET).await?) {
            Among::Platform(wall, _sealed) => Among::Platform(wall, ()),
            Among::Absent => Among::Absent,
            Among::Unreadable => Among::Unreadable,
        })
    }
}
