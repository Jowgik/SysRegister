//! The seal of a wall read back through the open walls (design.md E5): where its chain ends, its stored chain, the proof of one act and
//! the door to the whole verification, which `sealing` makes (`Work::verify`). It stands above the writer and the walls; `sealing`
//! names neither.

mod declaring;
mod last_of;
mod stored_chain;
mod verification;
