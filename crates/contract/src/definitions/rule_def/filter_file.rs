//! Is which members of a node a count takes, as the file writes it.

use crate::definitions::Fault;
use operators::rule::Filter;
use serde::Deserialize;

/// Which kinds of member a count takes, as the file writes it: `"any"`, or `{"only": "<a kind's name>"}`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KindWord {
    /// A member of any kind.
    Any,
    /// Only a member of the kind of this name.
    Only(String),
}

/// Which states of a member a count takes, as the file writes it: `"any"`, `{"only": "<a state's name>"}`, or `{"one_of": [..]}`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StateWord {
    /// A member in any state.
    Any,
    /// Only a member in the state of this name.
    Only(String),
    /// A member in one of these states, two or more, each named once.
    OneOf(Vec<String>),
}

/// Which members of a node a count takes, as the file writes it: by their kind and by their state, both written, none assumed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FilterFile {
    kind: KindWord,
    state: StateWord,
}

impl FilterFile {
    /// The filter, made by the operators crate's own doors.
    ///
    /// # Errors
    /// `Unit` with the abstract unit's refusal of a name a text column does not hold.
    pub(super) fn filter(&self) -> Result<Filter, Fault> {
        let of_kind = match &self.kind {
            KindWord::Any => Filter::all(),
            KindWord::Only(name) => Filter::all().of_kind(name).map_err(Fault::Unit)?,
        };
        match &self.state {
            StateWord::Any => Ok(of_kind),
            StateWord::Only(name) => of_kind.in_state(name).map_err(Fault::Unit),
            StateWord::OneOf(names) => {
                let Some((first, rest)) = names.split_first() else { return Err(Fault::ShapeWrong) };
                let rest: Vec<&str> = rest.iter().map(String::as_str).collect();
                of_kind.in_states(first, &rest).map_err(Fault::Unit)
            }
        }
    }
}
