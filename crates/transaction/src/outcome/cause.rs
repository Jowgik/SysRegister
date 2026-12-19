//! What a refused transaction holds as its cause.

/// What a refused transaction holds as its cause: the refusal of the unit it came from. The transaction atom holds a cause
/// and names no unit's refusal: which refusals there are is the engine's, which owns the enum of them (`engine::cause`), so
/// the atom stands below every unit whose refusal can refuse a transaction. Its code is stored as its number beside its pass
/// path (`base::Passed`), and read back from the two by `Passed::from_stored` and by nothing else.
pub trait Cause: Clone + Eq + std::fmt::Debug + base::Passed {
    /// The cause's code.
    fn code(&self) -> &'static str;

    /// The cause's number, the digits of its code, as the store holds it: the number its own `coded!` table reads at compile
    /// time, never parsed from the code at run time.
    #[must_use]
    fn number(&self) -> i64;
}
