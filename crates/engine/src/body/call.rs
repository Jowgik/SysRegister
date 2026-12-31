//! The call an act makes, on the wire.

use crate::body::operation::OperationBody;
use crate::body::value::ValueBody;
use crate::refusal::Refusal;
use base::id;
use serde::Deserialize;
use unit::operations::{Arguments, Item};

/// One argument of a call: the parameter's name and the value.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArgumentBody {
    pub(super) parameter: String,
    pub(super) value: ValueBody,
}

/// One existing unit handed to a call as the argument of a unit parameter.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandedBody {
    pub(super) parameter: String,
    pub(super) unit: String,
}

/// One item of a list argument (ADR 0018): each value and each existing unit by the name of its field, which `parameter` holds.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemBody {
    arguments: Vec<ArgumentBody>,
    units: Vec<HandedBody>,
}

/// The items given for one list parameter.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListBody {
    parameter: String,
    items: Vec<ItemBody>,
}

/// The call an act makes: an operation kind with the one grant it is signed under, its arguments and the units it is handed.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallBody {
    pub(super) name: String,
    pub(super) version: i64,
    pub(super) grant: OperationBody,
    pub(super) arguments: Vec<ArgumentBody>,
    pub(super) units: Vec<HandedBody>,
    /// The items of each list parameter. Absent in a body that gives no list, as every body signed before ADR 0018 is: it replays as
    /// written, and a kind that declares a list refuses it `ArgumentMissing`.
    pub(super) lists: Option<Vec<ListBody>>,
}

/// The fact values and the units a group of a call gives, each by its name, through the one parser of a value and of an id.
fn item(arguments: &[ArgumentBody], units: &[HandedBody]) -> Result<Item, Refusal> {
    let facts = arguments.iter().map(|argument| Ok((argument.parameter.as_str(), argument.value.value()?))).collect::<Result<Vec<_>, Refusal>>()?;
    let units = units.iter().map(|each| Ok((each.parameter.as_str(), id::parse(&each.unit)?))).collect::<Result<Vec<_>, Refusal>>()?;
    Ok(Item::of(&facts, &units))
}

impl CallBody {
    /// Every argument of the call, its lists among them, as the caller gave them.
    ///
    /// # Errors
    /// The refusal of a value or an id that is not one.
    pub(super) fn given(&self) -> Result<Arguments, Refusal> {
        let mut given = Arguments::from(item(&self.arguments, &self.units)?);
        // A body with no `lists` names none.
        let lists: &[ListBody] = match &self.lists {
            Some(lists) => lists,
            None => &[],
        };
        for list in lists {
            given = given.listing(&list.parameter, list.items.iter().map(|each| item(&each.arguments, &each.units)).collect::<Result<_, _>>()?);
        }
        Ok(given)
    }
}

/// What the act calls: no operation kind, or one.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CalledBody {
    Nothing,
    Kind(CallBody),
}
