//! Gives the condition that a fact's line holds a test.

use crate::keyed::key::Key;
use crate::keyed::page::asked::Page;
use crate::keyed::page::inside::inside;
use crate::keyed::page::segment::Segment;
use crate::keyed::page::value_test::Test;
use crate::record::fact::FactColumn;
use crate::stored::Cell;
use base::fact::FactType;
use sea_query::{Condition, DynIden, Expr, ExprTrait, Func, SimpleExpr};

impl Page {
    /// The condition that the whole numbers of the facts read as `line` lie from `least` to `most`, each included, both of one
    /// segment, so the bytes between their encodings are the numbers between them.
    pub(super) fn between(line: &DynIden, least: i64, most: i64) -> SimpleExpr {
        let key = Key::bounded_of(line);
        key.clone().gte(Cell::Bytes(least.to_be_bytes().to_vec()).value()).and(key.lte(Cell::Bytes(most.to_be_bytes().to_vec()).value()))
    }

    /// The condition no fact holds: a test that names no number.
    pub(super) fn nothing() -> SimpleExpr {
        Expr::val(1).eq(2)
    }

    /// The condition that the facts read as `line` hold `test`, by the key the test names.
    pub(super) fn holds(test: &Test, line: &DynIden) -> SimpleExpr {
        match test {
            Test::Whole { low, high } => {
                let negative = inside(*low, *high, &Segment::Negative).map(|(least, most)| Self::between(line, least, most));
                let other = inside(*low, *high, &Segment::Other).map(|(least, most)| Self::between(line, least, most));
                match (negative, other) {
                    (Some(below), Some(above)) => Condition::any().add(below).add(above).into(),
                    (Some(only), None) | (None, Some(only)) => only,
                    (None, None) => Self::nothing(),
                }
            }
            Test::Flag(flag) => Key::bounded_of(line).eq(Cell::Bytes(vec![u8::from(*flag)]).value()),
            Test::Words(words) => {
                let bytes = Cell::Bytes(words.clone().into_bytes()).value();
                Expr::col((line.clone(), FactColumn::Tag))
                    .eq(FactType::Text.number())
                    .and(Key::equal_of(line).eq(Func::md5(Expr::val(bytes.clone()))))
                    .and(Key::words_of(line).eq(bytes))
            }
        }
    }
}
