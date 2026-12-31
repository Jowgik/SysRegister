//! The call a command makes, with its personal arguments withheld.

use crate::command::realized::Realized;
use crate::command::whole::Command;
use crate::kind_rules::kinds::WallKinds;
use base::fact::FactValue;
use base::id::Uuid;
use unit::operations::Source;

/// The call a command makes, as a read shows it: the operation kind, the version called, each argument by its parameter, the
/// existing units handed in by theirs and the items of each list by its own. Made only by `Command::call_shown`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallShown {
    name: String,
    version: i64,
    arguments: Vec<(String, Argument)>,
    units: Vec<(String, Uuid)>,
    lists: Vec<(String, Vec<ItemShown>)>,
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

    /// The items the call gave for each list, by the name of its parameter.
    #[must_use]
    pub fn lists(&self) -> &[(String, Vec<ItemShown>)] {
        &self.lists
    }
}

/// One item of a list a call gave, as a read shows it: each value by its field, a personal one withheld as an argument is, and each
/// existing unit by its field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemShown {
    arguments: Vec<(String, Argument)>,
    units: Vec<(String, Uuid)>,
}

impl ItemShown {
    /// The values, each with the name of its field.
    #[must_use]
    pub fn arguments(&self) -> &[(String, Argument)] {
        &self.arguments
    }

    /// The existing units, each with the name of its field.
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
            let shown = |source: Source<'_>, value: &FactValue| if personal.holds(&source) { Argument::Withheld } else { Argument::Shown(value.clone()) };
            let arguments = arguments.iter().map(|(parameter, value)| (parameter.clone(), shown(Source::Argument(parameter), value))).collect();
            let lists = naming
                .lists()
                .iter()
                .map(|(list, items)| {
                    let items = items.iter().map(|item| ItemShown {
                        arguments: item.facts().iter().map(|(field, value)| (field.clone(), shown(Source::Field { list, field }, value))).collect(),
                        units: item.units().to_vec(),
                    });
                    (list.clone(), items.collect())
                })
                .collect();
            CallShown { name: String::from(name), version, arguments, units: naming.handed().to_vec(), lists }
        })
    }
}
