//! A wall's grants and their scopes as words (design.md 4.5: "A grant names an operation at a level"; defects.md row 139): the operation
//! each grant node grants and the clauses that narrow it, read from the grant's own row. Who holds a grant is the members of its node,
//! which `GET /v1/walls/{wall}/nodes/{node}/members` answers, so no second list of holders is given here.

mod answers;
mod page;
mod shaping;

pub use answers::{ClauseAnswer, GrantAnswer, GrantsAnswer};
