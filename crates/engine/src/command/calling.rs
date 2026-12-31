//! A command that calls an operation kind.

use crate::command::act_fact::ActFacts;
use crate::command::content::Content;
use crate::command::origination::Origination;
use crate::command::realized::Realized;
use crate::command::whole::Command;
use crate::grant::{self, Naming};
use action::operation::Operation;
use base::fact::FactValue;
use base::id::Uuid;
use unit::operations::Arguments;

impl Command {
    /// The command calls the operation kind named `name` at `version` (docs/design.md 4.1, 4.2 and 4.5): one operation with the
    /// kind's one grant, expanded by the caller into the primitives of the kind's steps in this one command, each within the act
    /// ceiling. The caller names the kind and does not hand it in: the wall writer takes the kind version from the kinds its wall
    /// holds, holds the arguments to its parameters and the content to its steps, and checks the grant against it when the act is
    /// decided. `grant` is the operation the command's trigger is signed under, which must be the held kind's. The call is in the
    /// command's hash, so what was signed is the call made.
    ///
    /// # Errors
    /// The unit crate's refusal of the kind's pin (`unit::Pinned::of`), whole: the abstract unit's refusal of a name a text column does
    /// not hold, or the record unit's `VersionBelowOne`.
    pub fn calling(self, name: &str, version: i64, grant: Operation, arguments: &[(&str, FactValue)]) -> Result<Self, unit::refusal::Refusal> {
        self.calling_handing(name, version, grant, arguments, &[])
    }

    /// The command calls as `calling`, handing in the existing unit of each unit parameter the operation kind declares: `units` names a
    /// parameter and the id of the unit its argument is (founder, 2026-11-19, atoms-and-units). The id is held in the call, in its hash
    /// and in its stored command, and is never a fact; the writer checks that the unit exists in its wall and is of the kind the
    /// parameter names (`UnitArgumentUnknown`, `UnitArgumentWrongKind`).
    ///
    /// # Errors
    /// As `calling`.
    pub fn calling_handing(self, name: &str, version: i64, grant: Operation, arguments: &[(&str, FactValue)], units: &[(&str, Uuid)]) -> Result<Self, unit::refusal::Refusal> {
        let naming = units.iter().fold(Naming::of(unit::Pinned::of(name, version)?, grant, arguments), |naming, (parameter, unit)| naming.with_unit(parameter, *unit));
        Ok(self.calling_naming(naming))
    }

    /// The command calls as `calling_handing`, giving `arguments` whole: its fact values, its units and the items of each list parameter
    /// the operation kind declares, each item one value for each field of the list (ADR 0018). Every one of them is held in the call, in
    /// its hash and in its stored command.
    ///
    /// # Errors
    /// As `calling`.
    pub fn calling_giving(self, name: &str, version: i64, grant: Operation, arguments: Arguments) -> Result<Self, unit::refusal::Refusal> {
        Ok(self.calling_naming(Naming::giving(unit::Pinned::of(name, version)?, grant, arguments)))
    }

    /// The command as the call it makes: its origination and its content, which holds the one kind it calls. A call has no node fact and
    /// no trigger fact, so a command that states one is not a call.
    #[must_use]
    pub(crate) fn into_call(self) -> grant::Call {
        let Self { origination, trigger_facts: _stated, trigger_under: _named, node_facts: _asked, content, stored: _stored } = self;
        grant::Call::of(origination, content)
    }

    /// The command a call is: its origination and its content, with no fact of the trigger or of the node.
    #[must_use]
    pub(crate) const fn called(origination: Origination, content: Content) -> Self {
        Self { origination, trigger_facts: ActFacts::Unstated, trigger_under: Realized::Generic, node_facts: Vec::new(), content, stored: None }
    }

    /// The command calls as `naming` says, which may hand in existing units (`Naming::with_unit`); `calling` of a call that hands in none.
    #[must_use]
    pub(crate) fn calling_naming(mut self, naming: Naming) -> Self {
        self.content.calling = Realized::Kind(naming);
        self
    }
}
