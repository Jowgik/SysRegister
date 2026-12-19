//! Table (founder-rulings.md#hash-and-seal, "1. per table"): the tables of the record a commit's leaves are written in. Its one
//! home is the store's (`store::table`), because the store names every table and the seal reads the store, not the reverse.

pub use store::table::Table;
