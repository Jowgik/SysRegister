//! The call a command makes, with its personal arguments withheld.

use crate::command::realized::Realized;
use crate::command::whole::Command;
use crate::kind_rules::kinds::WallKinds;
use base::fact::FactValue;
use base::id::Uuid;

/// The call a command makes, as a read shows it: the operation kind, the version called, each argument by its parameter, and the
/// existing units handed in by theirs. Made only by `Command::call_shown`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallShown {
    name: String,
    version: i64,
    arguments: Vec<(String, Argument)>,
    units: Vec<(String, Uuid)>,
}

/// One argument of a call, as a read shows it (design.md section 10: "Sensitive values are ciphertext under their own key").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Argument {
    /// The argument is no personal data: its value.
    Shown(FactValue),
    /// The argument is personal data, or the wall holds no kind at the version called that says it is not: its value is not shown.
    Withheld,
}

impl CallShown {
    /// The operation kind's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The version called.
    #[must_use]
    pub const fn version(&self) -> i64 {
        self.version
    }

    /// The arguments, each with the name of its parameter.
    #[must_use]
    pub fn arguments(&self) -> &[(String, Argument)] {
        &self.arguments
    }

    /// The existing units the call handed in, each with the name of its parameter.
    #[must_use]
    pub fn units(&self) -> &[(String, Uuid)] {
        &self.units
    }
}

impl Command {
    /// The call the command makes, or `Realized::Generic` for a command that calls no kind: each argument withheld by the one rule the
    /// stored command is sealed by (`Naming::personal`), read under the kinds `kinds` the wall holds in force.
    pub(crate) fn call_shown(&self, kinds: &WallKinds) -> Realized<CallShown> {
        self.content.calling.as_ref().map(|naming| {
            let personal = naming.personal(kinds, &kinds.sensitive_attributes());
            let (name, version, _grant, arguments) = naming.parts();
            let arguments = arguments.iter().map(|(parameter, value)| (parameter.clone(), if personal.holds(parameter) { Argument::Withheld } else { Argument::Shown(value.clone()) })).collect();
            CallShown { name: String::from(name), version, arguments, units: naming.handed().to_vec() }
        })
    }
}
