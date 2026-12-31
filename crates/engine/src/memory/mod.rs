//! What a wall's writer decides from (docs/design.md, section 8: "Decisions read memory, never the database."): the current
//! memberships of the wall (the roster), the nodes it holds, its starts, each unit's last version, last fact of each attribute and
//! holding in each measure, made from the paths. It is loaded once, at the writer's start, by `Memory::load`, the
//! one function that reads the database for it, and is kept by the writer's own writes (`Memory::keep`), act by act. When a
//! batch is rolled back the writer loads it again, so memory is never ahead of what the database holds.
//!
//! Keyed by node and by member, never searched by unit: the roster holds a map for each, and the grant nodes are a map from
//! node to operation.

pub mod absorb;
pub mod authority;
pub mod batching;
pub mod built_in;
pub mod census;
mod census_judged;
pub mod chains;
mod counted;
pub mod declare;
pub mod declared;
pub mod facts;
pub mod grants;
pub mod holdings;
pub mod index;
pub mod keep;
pub mod keys;
pub mod kinds;
pub mod last_time;
pub mod load;
pub mod members;
pub mod node_rows;
pub mod nodes;
pub mod owners;
pub mod placed;
pub mod read_grants;
pub mod refusals;
pub mod repeating;
pub mod root;
pub mod sealed;
pub mod stage;
pub mod staged;
pub mod standing;
pub mod starts;
pub mod stored_acts;
pub mod stored_nodes;
pub mod stored_owners;
pub mod stored_root;
pub mod tallied;
pub mod unique;
pub mod used;
pub mod versions;
pub mod whole;

pub use batching::Batching;
pub use chains::Stated;
pub use node_rows::NodeRows;
pub use nodes::NodesAsked;
pub use owners::Owner;
pub use refusals::Refusals;
pub use root::Rooted;
pub use staged::{Staged, Staging};
pub use stored_acts::ActsRead;
pub use whole::Memory;
