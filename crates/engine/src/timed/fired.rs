//! When a scheduled kind last fired on a unit.

/// When a scheduled kind last fired on a unit: never, or at a due time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fired {
    /// It has not fired on the unit.
    Never,
    /// It last fired at this due time.
    At(i64),
}
