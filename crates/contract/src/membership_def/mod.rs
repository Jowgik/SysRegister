//! The membership atom of the definitions file (design.md section 3; founder, 2026-11-27: "yes. how would they connect otherwise?"):
//! the part of a kind that holds the node's states, the kinds its members may be, a count rule for every pair of a node state and a
//! member state, the pair rule, the duplicate rule and the direction. A unit carries no relation fact (founder-rulings.md#place, "kinds
//! connect by nodes"), so a Sale names its Vehicle and its Buyer by being joined with them in a node of a kind that names those member
//! kinds. `MembershipFile::compile_ruled` makes the kind's body through the unit crate's own door (`Membership::stating`, `rule`,
//! `ruled`, `declared`, `of_member_kinds`), so each part is held to the checks the same part made in Rust is held to; the rules over the
//! node are the kind's `rules`, in the one rule grammar (`definitions::rule_def`; ADR 0020). A membership holds no role
//! (founder-rulings.md#atoms-and-units, "remove them. role is a representation"): direction is by nesting, who may act is a grant.
//!
//! The file's fact names are turned to attribute ids by the caller (`names`), which also gives the state fact, so this part holds no
//! name table of its own.

mod compiling;
pub mod membership_file;

pub use membership_file::{CountWord, DirectionWord, DuplicatesWord, MembershipFile, PairFile, PairsWord};
