//! The act a dump is read through.

/// Which act of the wall's sequence a dump is read through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Through {
    /// The wall's last act, as the export's answer reads it.
    Last,
    /// The act the dump's address names.
    At(i64),
}
