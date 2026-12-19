//! The declarations a wall holds: the attributes a fact may state with their value type, and the measures a unit may hold value
//! in. Founder, 2026-11-11 (founder-rulings.md#fact-and-unit): "don't build kinds. the kinds are given for completeness test
//! only. we haven't decided kinds and upper layers after unit", then "no kinds in the core units." So no kind is declared here:
//! a kind is built only inside a test. What the value and fact slots carry is not ruled (founder-rulings.md#value:
//! "they leave core" for Measure and Attribute), so these two declarations stay as the engine held them, per wall, until he
//! rules. Each is a sealed value made only by its parser, each row stored through the unit's `Stored` contract. A node holds no
//! value and kinds connect through nodes (founder-rulings.md#place): nothing here declares a node or a membership. The check
//! of a fact against its declaration is the wall writer's (design.md section 6, step 5: "Unit checks: type, limits, sides |
//! Wall writer"), so the declarations are the engine's and no atom names them. The decisions are pure; how a row is written
//! and read back is `stored`, the tables are the store's, and the engine's reads hand the rows in (`crate::declared`).

pub mod declarations;
pub mod end;
pub mod fact;
pub mod format;
mod letter;
mod mark;
pub mod measure;
pub mod name;
mod parts;
mod punctuation;
pub mod refusal;
pub mod stored;
mod symbol;
pub mod terms;
pub mod unicode;

pub use declarations::Declarations;
pub use terms::Terms;
