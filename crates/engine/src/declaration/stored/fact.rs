//! How a fact declaration's row is written and read back.

use crate::declaration::end::Declared;
use base::fact::{FactType, Need};
use crate::declaration::fact::{Choices, FactDeclarationRow, Parts, StatedLimits};
use crate::declaration::format::{bits, parse};
use crate::declaration::refusal::FactRefusal;
use base::refusal::Refusal as UnitRefusal;
use sea_query::TableCreateStatement;
use store::declaration::fact::FactDeclarationColumn;
use store::stored::{Cell, Cells, Kind, Lends, Reads, Stored};
use base::mark::Read;

impl<M> ::store::stored::Reaches for FactDeclarationRow<M> {
    const REACH: ::store::stored::Reach<Self::Column> =
        ::store::stored::Reach::of(::store::table::Table::FactDeclarations, FactDeclarationColumn::Wall, FactDeclarationColumn::Tx, ::store::stored::Cover::Leaf, ::store::stored::Keep::Nothing);
}

impl<M> Stored for FactDeclarationRow<M> {
    type Mark = M;
    type Column = FactDeclarationColumn;
    const SEALING: ::store::stored::Sealing<Self::Column> = ::store::stored::Sealing::Reached(<Self as ::store::stored::Reaches>::REACH);
    type Refusal = FactRefusal;

    fn table() -> TableCreateStatement {
        FactDeclarationColumn::create()
    }

    fn columns() -> Vec<FactDeclarationColumn> {
        FactDeclarationColumn::row().collect()
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let declaration = self.declaration();
        let limits = declaration.limits();
        let (low, high) = limits.span();
        let (format, choices) = match limits.parts() {
            Parts::Formatted(format, choices) => (
                Cell::Int(bits(format)),
                match choices {
                    Choices::Only(allowed) => Cell::Bytes(Choices::encoded(allowed)),
                    Choices::Any => Cell::Absent(Kind::Bytes),
                },
            ),
            Parts::Scaled(scale) => (Cell::Int(scale.digits()), Cell::Absent(Kind::Bytes)),
            Parts::Spanned => (Cell::Absent(Kind::Int), Cell::Absent(Kind::Bytes)),
        };
        Ok(vec![
            Cell::Id(Declared::wall(self)),
            Cell::Id(Declared::tx(self)),
            Cell::Int(Declared::line(self)),
            Cell::Id(declaration.attribute()),
            Cell::Int(limits.fact_type().number()),
            Cell::Int(low),
            Cell::Int(high),
            format,
            choices,
            Cell::Int(declaration.need().number()),
        ])
    }
}

impl Lends for FactDeclarationRow {}

impl Reads for FactDeclarationRow<Read> {
    fn read(cells: &dyn Cells<FactDeclarationColumn>) -> Result<Self, FactRefusal> {
        let (wall, tx, line) = (cells.id(&FactDeclarationColumn::Wall)?, cells.id(&FactDeclarationColumn::Tx)?, cells.int(&FactDeclarationColumn::Line)?);
        let attribute = cells.id(&FactDeclarationColumn::Attribute)?;
        let fact_type = FactType::from_number(cells.int(&FactDeclarationColumn::FactType)?)?;
        let (low, high) = (cells.int(&FactDeclarationColumn::Low)?, cells.int(&FactDeclarationColumn::High)?);
        let format = cells.int_or_absent(&FactDeclarationColumn::Format)?;
        let choices = cells.bytes_or_absent(&FactDeclarationColumn::Choices)?;
        // The format column holds a text's format or a decimal's scale and the choices column a text's allowed values; a
        // column the fact type does not take is refused, never ignored.
        let stated = match fact_type {
            FactType::Text => {
                let bits = parse(format.ok_or(FactRefusal::LimitsMissing)?)?;
                match choices {
                    None => StatedLimits::text(low, high, bits),
                    Some(encoded) => {
                        let allowed = Choices::decoded(encoded)?;
                        StatedLimits::text_of(low, high, bits, &allowed.iter().map(String::as_str).collect::<Vec<&str>>())
                    }
                }
            }
            FactType::Decimal => {
                if choices.is_some() {
                    return Err(FactRefusal::LimitNotOfType);
                }
                StatedLimits::decimal(format.ok_or(FactRefusal::LimitsMissing)?, low, high)
            }
            FactType::Time | FactType::Amount | FactType::YesNo | FactType::Bytes | FactType::Number => {
                if format.is_some() || choices.is_some() {
                    return Err(FactRefusal::LimitNotOfType);
                }
                StatedLimits::spanned(&fact_type, low, high)?
            }
        };
        let stated = stated.needing(Need::from_number(cells.int(&FactDeclarationColumn::Required)?)?);
        Self::stored(wall, tx, line, attribute, &stated)
    }
}
