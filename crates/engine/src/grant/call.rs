//! What a caller sends to call an operation kind.

use crate::command::content::Content;
use crate::command::origination::Origination;
use crate::command::whole::Command;
use action::operation::Operation;
use base::fact::FactValue;
use base::id::Uuid;
use unit::operations::Arguments;

/// A call: what a caller sends to call an operation kind. It holds the kind's name and version, the grant its trigger is signed under
/// and the arguments, and nothing else: it has no way to start a unit, change one, join, leave or move value, so a change set cannot be
/// put beside it (`tests/call_binding/programs`: the program that gives a call a start does not compile). The wall writer expands it
/// (`Naming::expand`).
#[derive(Debug, Clone)]
pub struct Call {
    /// Who signs the call; set by `Call::new` and by `Call::handing` (command.rs), which also names units.
    origination: Origination,
    /// The content of the call: its transaction, its reason and the one kind it calls, and no change set of a caller's.
    content: Content,
}

impl Call {
    /// The call of a command that calls a kind and holds nothing else (`Command::into_call`): its one door.
    pub(crate) const fn of(origination: Origination, content: Content) -> Self {
        Self { origination, content }
    }

    /// A call under `origination` of the operation kind `name` at `version`, its trigger signed under `grant`, with `arguments`, for
    /// `reason`.
    ///
    /// # Errors
    /// The one check of a reason (`transaction::stated_reason`), or the refusal of the kind's pin by `Command::calling`, whole.
    pub fn new(origination: impl Into<Origination>, reason: String, name: &str, version: i64, grant: Operation, arguments: &[(&str, FactValue)]) -> Result<Self, crate::refusal::Refusal> {
        Ok(Command::new(origination, reason, Vec::new())?.calling(name, version, grant, arguments).map_err(crate::kind_rules::refusal::Rule::Unit)?.into_call())
    }

    /// The id of the transaction the call asks for.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.content.transaction()
    }
}

impl Call {
    /// A call as `Call::new`, handing in the existing unit of each unit parameter the operation kind declares: `units` names a parameter
    /// and the id of the unit its argument is (founder, 2026-11-19, atoms-and-units). The id is held in the call, in its hash and in its
    /// stored command, and is never a fact; the writer checks that the unit exists in its wall, is of the kind the parameter declares and
    /// is acted for by the call's agent.
    ///
    /// # Errors
    /// As `Call::new`.
    pub fn handing(origination: impl Into<Origination>, reason: String, name: &str, version: i64, grant: Operation, arguments: &[(&str, FactValue)], units: &[(&str, Uuid)]) -> Result<Self, crate::refusal::Refusal> {
        Ok(Command::new(origination, reason, Vec::new())?.calling_handing(name, version, grant, arguments, units).map_err(crate::kind_rules::refusal::Rule::Unit)?.into_call())
    }

    /// A call as `Call::handing`, giving `arguments` whole, the items of each list parameter among them (`Command::calling_giving`).
    ///
    /// # Errors
    /// As `Call::new`.
    pub fn giving(origination: impl Into<Origination>, reason: String, name: &str, version: i64, grant: Operation, arguments: Arguments) -> Result<Self, crate::refusal::Refusal> {
        Ok(Command::new(origination, reason, Vec::new())?.calling_giving(name, version, grant, arguments).map_err(crate::kind_rules::refusal::Rule::Unit)?.into_call())
    }
}

impl From<Call> for Command {
    fn from(call: Call) -> Self {
        let Call { origination, content } = call;
        Self::called(origination, content)
    }
}
