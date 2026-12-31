//! Start (founder-rulings.md#start; rule 3; rule 4): a unit exists by its start, the transaction that stated its first facts and,
//! where a path of that transaction reaches or leaves it, its first holdings. A unit's required properties are its id, time,
//! hash, seal, state and facts; value is not one of them (founder-rulings.md#atoms-and-units, 2026-11-12). The row holds
//! the unit's wall, its id, its start transaction and, set once and never changed, whether it may owe and whether it may
//! hold (rule 4). The core sets no least count of facts (founder, 2026-11-12, on JG314: "retire? update."): which
//! facts a start must state is its declaration's, checked by the engine. A start has no line of value: a holding changes only
//! by the paths of a transaction (design.md, section 5), and `Holdings::of` refuses a balance that rule 4 refuses for the
//! unit's own sides. The unit's id is issued by `base::id::Uuid::issue`, never chosen.

pub mod born;
mod identity;
pub mod modded;
pub mod modding;
pub mod pinned;
mod pinned_bytes;
pub mod standing;
pub mod start_row;
pub mod started;
pub mod under;
mod under_bytes;

pub use born::Born;
pub use modded::Modded;
pub use modding::{Modding, ModdingCase};
pub use pinned::Pinned;
pub use standing::Standing;
pub use start_row::Start;
pub use started::Started;
pub use under::Under;
