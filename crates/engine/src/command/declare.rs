//! One declaration a command makes.

use crate::declaration::fact::FactDeclaration;
use crate::timed::KindStatement;
use base::id::Uuid;

/// One declaration a command makes: a fact a unit may state, with its type and limits, or a measure a unit may hold value in.
/// Each is made only by its parser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Declare {
    /// A fact, with its type and its limits.
    Fact(FactDeclaration),
    /// A measure.
    Measure(Uuid),
    /// A kind of trigger declared by the act itself: the old door, retired (founder, 2026-12-17: "as this is the first public release,
    /// I don't see any reason to keep old door"). Its case is kept so the command's codec reads and hashes every stored form; an act
    /// that carries it is refused (`timed::refusal::Refusal::DeclaringDoorRetired`, JG1451), and a wall takes a trigger kind by its move act.
    Kind(KindStatement),
}
