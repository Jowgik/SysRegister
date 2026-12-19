//! The database's time for a wall's batches, read while the caller prepares its command (docs/design.md, section 9: "time never
//! goes back"; founder-rulings.md#the-test, "db time."). A caller that sends a command asks for a reading first (`Time::ask`) and
//! proves its command's signature while the reading is on its way; the decider, deciding a batch, takes the reading its commands
//! asked for (`Time::reading`), so the round trip to the database is not on the decider's path. One task reads the time, one
//! reading at a time, each reading covering every ask made before it was sent: readings are one stream, each never before the one
//! before it (the database's clock does not go back), so the time of a batch is never before the time of the batch before it, and
//! a command's time is never before the instant it was sent.

pub mod arrival;
mod asking;
mod awaiting;
pub mod reading;
pub mod shared;
mod task;
pub mod ticket;

pub use arrival::Arrival;
pub use reading::Reading;
pub use shared::Time;
pub use ticket::Ticket;
