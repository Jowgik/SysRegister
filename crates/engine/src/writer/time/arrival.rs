//! What a command brings to the decider from its caller's task.

use super::ticket::Ticket;

/// What a command brings to the decider from its caller's task: the check of its trigger's signature and the ask for the time,
/// each a case of its own when it was not made.
#[derive(Debug)]
pub struct Arrival {
    /// The signature check, or that none was made.
    checked: crate::writer::Precheck,
    /// The ask for the time, or that none was made.
    ticket: Ticket,
}

impl Arrival {
    /// A command that brings nothing.
    #[must_use]
    pub const fn none() -> Self {
        Self { checked: crate::writer::Precheck::Whole, ticket: Ticket::Unasked }
    }

    /// A command that brings the check `checked` and the ticket `ticket`.
    pub(crate) const fn of(checked: crate::writer::Precheck, ticket: Ticket) -> Self {
        Self { checked, ticket }
    }

    /// The signature check, or that none was made.
    pub(crate) const fn checked(&self) -> &crate::writer::Precheck {
        &self.checked
    }

    /// The ask for the time, or that none was made.
    pub(crate) fn ticket(&self) -> Ticket {
        self.ticket.clone()
    }
}
