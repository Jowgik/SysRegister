//! A planted `coded!` table: one code given twice, and one given once beside it, so the uniqueness check is held to both.
//! Never compiled: a fixture of the check.

pub enum Planted {
    First,
    Second,
    Once,
}

base::coded! {
    Planted passes []
    First = "JG1",
    Second = "JG1",
    Once = "JG2",
}
