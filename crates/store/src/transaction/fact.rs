//! The transaction facts table: the table's shape, its cells and its reading are written once, by `crate::held`; this file
//! names the table.


crate::schema!(TransactionFacts = 18 => "transaction_facts" => "The transaction facts table: the facts each transaction states."; step TransactionFacts = 23, Record, Compatible, "transaction facts", || Statement::Create(Box::new(tagged(<TransactionFactRow>::table()))));

use crate::held::FactTable;
use crate::stored::shared;
use crate::transaction::Column as TransactionColumn;
use transaction::fact::Row;
use transaction::refusal::Refusal;
use sea_query::Iden;

/// The table of transaction facts and its columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Column {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The transaction the fact belongs to.
    Transaction,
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
            Self::Table => crate::table::Table::TransactionFacts.name(),
            Self::Wall => shared::WALL,
            Self::Transaction => "transaction_id",
            Self::Attribute => "attribute_id",
            Self::FactType => "fact_type",
            Self::Value => "value",
        }
    }
}

/// The names of the transaction facts table's keys and checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Constraint {
    /// An attribute once in its transaction.
    Key,
    /// A fact's transaction exists.
    Transaction,
    /// The fact type is one of the six.
    TypeKnown,
}

impl Iden for Constraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "transaction_facts_key",
            Self::Transaction => "transaction_facts_transaction",
            Self::TypeKnown => "transaction_facts_type_known",
        }
    }
}

impl FactTable for Column {
    type Constraint = Constraint;
    type Atom = TransactionColumn;
    type Refusal = Refusal;
    const TABLE: Self = Self::Table;
    const WALL: Self = Self::Wall;
    const HOLDER: Self = Self::Transaction;
    const ATTRIBUTE: Self = Self::Attribute;
    const FACT_TYPE: Self = Self::FactType;
    const VALUE: Self = Self::Value;
    const KEY: Constraint = Constraint::Key;
    const HELD: Constraint = Constraint::Transaction;
    const TYPE_KNOWN: Constraint = Constraint::TypeKnown;
    const ATOM_TABLE: TransactionColumn = TransactionColumn::Table;
    const ATOM_WALL: TransactionColumn = TransactionColumn::Wall;
    const ATOM_ID: TransactionColumn = TransactionColumn::Id;
}

crate::held::stored!(Row, Column, transaction, TransactionFacts, Transaction);
