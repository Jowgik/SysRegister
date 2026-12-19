//! A value as the bytes it is compared by.

use crate::unique::comparison::Comparison;
use base::fact::FactValue;

impl Comparison {
    /// The bytes `value` is compared by under this comparison: its own encoding for exact or a value that is no text, and the
    /// folded text's bytes for an ignoring-case text.
    #[must_use]
    pub fn compared(&self, value: &FactValue) -> Vec<u8> {
        match self {
            Self::Exact => value.encode(),
            Self::IgnoringCase(table) => match value {
                FactValue::Text { 0: text, .. } => table.fold(text).into_bytes(),
                FactValue::Time { .. }
                | FactValue::Amount { .. }
                | FactValue::YesNo { .. }
                | FactValue::Bytes { .. }
                | FactValue::Number { .. }
                | FactValue::Decimal { .. } => value.encode(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::unique::{Comparison, FoldTable};
    use base::fact::FactValue;

    fn text(stated: &str) -> Result<FactValue, String> {
        FactValue::text(stated).map_err(|refusal| format!("{refusal:?}"))
    }

    /// `A-1` and `a-1` are one value ignoring case and two exact; the ASCII table and the Latin-1 table each fold their own letters.
    #[test]
    fn correct_an_ignoring_case_comparison_folds_and_exact_does_not() -> Result<(), String> {
        let (upper, lower) = (text("A-1")?, text("a-1")?);
        let (accented, small) = (text("À")?, text("à")?);
        let mut body = Vec::new();
        Comparison::ignoring_case().put(&mut body);
        let mut take: &[u8] = &body;
        let back = Comparison::get(&mut take).map_err(|refusal| format!("{refusal:?}"))?;
        let results = (
            Comparison::exact().compared(&upper) == Comparison::exact().compared(&lower),
            Comparison::ignoring_case().compared(&upper) == Comparison::ignoring_case().compared(&lower),
            Comparison::IgnoringCase(FoldTable::Ascii).compared(&accented) == Comparison::IgnoringCase(FoldTable::Ascii).compared(&small),
            Comparison::IgnoringCase(FoldTable::Latin1).compared(&accented) == Comparison::IgnoringCase(FoldTable::Latin1).compared(&small),
            back,
        );
        if results == (false, true, false, true, Comparison::ignoring_case()) {
            Ok(())
        } else {
            Err(format!("exact, ignoring case, and the pinned tables compared: got {results:?}"))
        }
    }
}
