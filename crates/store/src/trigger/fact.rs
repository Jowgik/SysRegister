//! The trigger facts table: the table's shape, its cells and its reading are written once, by `crate::held`; this file names
//! the table.


crate::schema!(TriggerFacts = 20 => "trigger_facts" => "The trigger facts table: the facts each trigger states."; step TriggerFacts = 29, Record, Compatible, "trigger facts", || Statement::Create(Box::new(tagged(<TriggerFactRow>::table()))));

use crate::held::FactTable;
use crate::stored::shared;
use crate::trigger::Column as TriggerColumn;
use trigger::fact::Row;
use trigger::refusal::Refusal;
use sea_query::Iden;

/// The table of trigger facts and its columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Column {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The trigger the fact belongs to.
    Trigger,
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
            Self::Table => crate::table::Table::TriggerFacts.name(),
            Self::Wall => shared::WALL,
            Self::Trigger => "trigger_id",
            Self::Attribute => "attribute_id",
            Self::FactType => "fact_type",
            Self::Value => "value",
        }
    }
}

/// The names of the trigger facts table's keys and checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constraint {
    /// An attribute once in its trigger.
    Key,
    /// A fact's trigger exists.
    Trigger,
    /// The fact type is one of the six.
    TypeKnown,
}

impl Iden for Constraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "trigger_facts_key",
            Self::Trigger => "trigger_facts_trigger",
            Self::TypeKnown => "trigger_facts_type_known",
        }
    }
}

impl FactTable for Column {
    type Constraint = Constraint;
    type Atom = TriggerColumn;
    type Refusal = Refusal;
    const TABLE: Self = Self::Table;
    const WALL: Self = Self::Wall;
    const HOLDER: Self = Self::Trigger;
    const ATTRIBUTE: Self = Self::Attribute;
    const FACT_TYPE: Self = Self::FactType;
    const VALUE: Self = Self::Value;
    const KEY: Constraint = Constraint::Key;
    const HELD: Constraint = Constraint::Trigger;
    const TYPE_KNOWN: Constraint = Constraint::TypeKnown;
    const ATOM_TABLE: TriggerColumn = TriggerColumn::Table;
    const ATOM_WALL: TriggerColumn = TriggerColumn::Wall;
    const ATOM_ID: TriggerColumn = TriggerColumn::Id;
}

crate::held::stored!(Row, Column, trigger, TriggerFacts, Trigger);
