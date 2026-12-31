//! The keeper: the engine's own key of a project, with which a signed-in owner's order makes a new secret key and ends an old one
//! (founder, 2026-12-03: "yes, do it like supabase and follow the list"; ADR 0005 section 4). Without it the only key that can begin a
//! key on a wall is one the developer still holds, so a developer who lost every secret could never hold one again.
//!
//! The keeper is one unit of the platform wall for each product the front founds a project of: the product, its project wall, the
//! developer who holds its keys, and the keeper's seed, a sensitive fact the engine seals as it seals the operator's secret
//! (`platform::OPERATOR_SECRET`): the key service holds its key and the record holds only the ciphertext. It is stated before the project
//! wall is founded, so there is no wall the front founded whose keeper is lost.
//!
//! Its type is the limit of its use: a `Keeper` is made and opened here alone, its seed is private, and the only acts it signs are a
//! wall's founding, a key's beginning, a key's end, and the start and the grants of the wall's platform administration agent
//! (`administering`, `webhook_keys`). Every one is a sealed act of the wall, with its reason.
//!
//! Every step is found again by what the record holds, so a call that stopped at any point is finished by the same call: the keeper is
//! read before one is made, a wall it founded is known by its own key's row, a key already begun is not begun twice, and the unit that
//! names a wall is stated after the wall is founded, so no unit names a wall that is not there.

pub mod administering;
pub mod administrator;
mod beginning;
pub mod closing;
mod closing_seats;
mod delete_bodies;
mod delete_shown;
mod end_key;
mod ending;
pub mod ground;
mod grounding;
mod holding;
mod key_bodies;
mod key_list;
mod key_shown;
mod keys_closed;
mod new_key;
pub mod order;
mod ordered_by;
mod raising;
mod read_signing;
pub mod seat;
mod seating;
pub mod signing;
mod standing_halves;
mod stands;
pub mod under;
mod unshown;
pub mod webhook_keys;
pub mod whole;
mod begun_by;
mod renewing;
pub mod restoring;

pub use administering::Administered;
pub use administrator::Administrator;
pub use closing::Closing;
pub use delete_bodies::{DeleteAnswer, DeleteBody};
pub use ground::Ground;
pub use key_bodies::{EndKeyBody, KeyAnswer, KeysAnswer, NewKeyAnswer, NewKeyBody};
pub use order::NewKey;
pub use seat::Seat;
pub use under::Under;
pub use webhook_keys::{Acting, Kinded};
pub use whole::Keeper;
