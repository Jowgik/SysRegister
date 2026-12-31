//! The call a command makes, as it was signed.

use crate::command::content::Content;
use crate::command::realized::Realized;
use crate::command::whole::Command;
use crate::grant::Naming;
use base::fact::FactValue;
use base::id::Uuid;
use unit::operations::Item;

impl Content {
    /// The existing units the content's call hands in, each with the unit parameter it is the argument of, when it calls a kind (a
    /// call may hand none); `Realized::Generic` when it calls no kind.
    pub(crate) fn handed_units(&self) -> Realized<&[(String, Uuid)]> {
        self.calling.as_ref().map(Naming::handed)
    }

    /// The operation kind the content calls, by its name and the version called, or `Realized::Generic` when it calls none.
    pub(crate) fn calling_kind(&self) -> Realized<(&str, i64)> {
        self.calling.as_ref().map(Naming::kind)
    }

    /// The call the content makes, as it was signed: the operation kind's name, the version called and the arguments, one for each
    /// parameter, when it calls a kind; `Realized::Generic` when it calls none. What a firing read of its unit is held here, in the
    /// command and so in the record.
    #[must_use]
    pub fn call_made(&self) -> Realized<CallMade<'_>> {
        self.calling.as_ref().map(|naming| {
            let (name, version, _grant, arguments) = naming.parts();
            CallMade { name, version, arguments, lists: naming.lists() }
        })
    }

    /// Every existing unit the content's call names: each unit argument and each unit field of each item of its lists; none for a
    /// content that calls no kind.
    pub(crate) fn units_named(&self) -> Vec<Uuid> {
        match &self.calling {
            Realized::Kind(naming) => {
                let listed = naming.lists().iter().flat_map(|(_list, items)| items).flat_map(Item::units);
                naming.handed().iter().chain(listed).map(|(_name, unit)| *unit).collect()
            }
            Realized::Generic => Vec::new(),
        }
    }
}

/// The call a command makes, as it was signed: the operation kind's name, the version called, one argument for each parameter given and
/// the items of each list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallMade<'a> {
    name: &'a str,
    version: i64,
    arguments: &'a [(String, FactValue)],
    lists: &'a [(String, Vec<Item>)],
}

impl<'a> CallMade<'a> {
    /// The operation kind's name.
    #[must_use]
    pub const fn name(&self) -> &'a str {
        self.name
    }

    /// The version called.
    #[must_use]
    pub const fn version(&self) -> i64 {
        self.version
    }

    /// The arguments, each with the name of its parameter.
    #[must_use]
    pub const fn arguments(&self) -> &'a [(String, FactValue)] {
        self.arguments
    }

    /// The items of each list, each list with the name of its parameter.
    #[must_use]
    pub const fn lists(&self) -> &'a [(String, Vec<Item>)] {
        self.lists
    }
}

impl Command {
    /// The call the command makes (`Content::call_made`): the operation kind's name, the version and the arguments, or
    /// `Realized::Generic` for a command that calls no kind.
    #[must_use]
    pub fn call_made(&self) -> Realized<CallMade<'_>> {
        self.content.call_made()
    }
}
