//! Whether a unit kind is open or closed (design.md 4.4, extended from block kinds to every unit kind; founder, 2026-11-18: "similar
//! to others, we define them, devs decide which to use or both to use."; "we mustn't limit users. we only enforce."). A developer
//! declares it for each kind: an open kind's units may be changed by a primitive act (start, state, retract, join, leave), its
//! rules still checked on every path (design.md 4.3); a closed kind's units change only through an operation the act calls, which
//! the writer expands to the primitives (design.md 4.2), so no primitive act dodges the guards and grants of the kind's operations
//! (brief.md, promise 2: "Developers must not be able to bypass mandatory engine rules through supported APIs."). The two cases are
//! the kind's own: there is no default, so a kind that does not state one does not build, and it is held in the kind's version, so a
//! new access is a new version.

use crate::refusal::Refusal;

/// How the units of a kind may be changed: by a primitive act as well as by an operation, or by an operation only.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Access {
    /// A primitive act may change the kind's units; the kind's rules are checked all the same.
    Open,
    /// The kind's units change only through an operation the act calls; a primitive act that no call expands is refused.
    Closed,
}

base::numbered!(Access, number, Refusal::AccessUnknown, Open = 1, Closed = 2);
