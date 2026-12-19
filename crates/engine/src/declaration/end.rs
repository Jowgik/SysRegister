//! The end of a declaration, written once for every kind of declaration (audit finding F, "ending machinery twice"): a
//! declaration is never changed, it is ended by a new row that names it. A fact declaration and a measure declaration
//! are ended the same way, so the end as stated, the reads (the selects of the declarations named and of the one an end
//! names, which declarations stand and the select of the ends that name them, all methods of the declared row's
//! `Endable`; which one an end names), and what an end row does (`ended!`) are here once. Each kind of declaration keeps
//! only its own row types, written out so compile proof seals them (a generic type is no shape it seals), and its own
//! rule of what a standing declaration allows. The functions are pure: the engine reads the rows and hands them in.

pub mod declared;
mod end_row;
pub mod endable;
pub mod ended;
pub mod ending;
mod names;

pub use declared::Declared;
pub(crate) use end_row::ended;
pub use endable::Endable;
pub use ended::Ended;
pub use ending::Ending;
