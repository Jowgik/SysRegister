//! The action facts table: the table's shape, its cells and its reading are written once, by `crate::held`; this file names
//! the table.


crate::schema!(ActionFacts = 2 => "action_facts" => "The action facts table: the facts each action states."; step ActionFacts = 30, Record, Compatible, "action facts", || Statement::Create(Box::new(tagged(<ActionFactRow>::table()))));

use crate::action::Column as ActionColumn;
use crate::held::FactTable;
use crate::stored::shared;
use action::fact::Row;
use action::refusal::Refusal;
use sea_query::Iden;

/// The table of action facts and its columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Column {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The action the fact belongs to.
    Action,
    /// The attribute.
    Attribute,
    /// The number of the fact's type.
    FactType,
    /// The value's bytes.
    Value,
}

impl Iden for Column {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => crate::table::Table::ActionFacts.name(),
            Self::Wall => shared::WALL,
            Self::Action => "action_id",
            Self::Attribute => "attribute_id",
            Self::FactType => "fact_type",
            Self::Value => "value",
        }
    }
}

/// The names of the action facts table's keys and checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constraint {
    /// An attribute once in its action.
    Key,
    /// A fact's action exists.
    Action,
    /// The fact type is one of the six.
    TypeKnown,
}

impl Iden for Constraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "action_facts_key",
            Self::Action => "action_facts_action",
            Self::TypeKnown => "action_facts_type_known",
        }
    }
}

impl FactTable for Column {
    type Constraint = Constraint;
    type Atom = ActionColumn;
    type Refusal = Refusal;
    const TABLE: Self = Self::Table;
    const WALL: Self = Self::Wall;
    const HOLDER: Self = Self::Action;
    const ATTRIBUTE: Self = Self::Attribute;
    const FACT_TYPE: Self = Self::FactType;
    const VALUE: Self = Self::Value;
    const KEY: Constraint = Constraint::Key;
    const HELD: Constraint = Constraint::Action;
    const TYPE_KNOWN: Constraint = Constraint::TypeKnown;
    const ATOM_TABLE: ActionColumn = ActionColumn::Table;
    const ATOM_WALL: ActionColumn = ActionColumn::Wall;
    const ATOM_ID: ActionColumn = ActionColumn::Id;
}

crate::held::stored!(Row, Column, action, ActionFacts, Action);
