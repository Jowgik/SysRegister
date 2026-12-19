//! The declarations' tables: fact and measure declarations and their ends, by their names, their columns and the statements
//! that create them. The declarations themselves and how a row of each is written and read back are the engine's
//! (`engine::declaration`), which holds the check of a fact against its declaration (design.md section 6, step 5); this crate
//! stands below the engine and names none of its types.

pub mod end;
pub mod fact;
pub mod measure;
