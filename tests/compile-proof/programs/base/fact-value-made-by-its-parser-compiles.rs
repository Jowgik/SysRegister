// expect: compiles
// Beside the raw variant: a fact value of text is made by its constructor, which runs the text's parser and refuses a text past
// its limit, and is read back with a rest pattern.
pub fn right(stated: &str) -> Result<usize, base::refusal::Refusal> {
    match base::fact::FactValue::text(stated)? {
        base::fact::FactValue::Text { 0: text, .. } => Ok(text.len()),
        base::fact::FactValue::Time { .. }
        | base::fact::FactValue::Amount { .. }
        | base::fact::FactValue::YesNo { .. }
        | base::fact::FactValue::Bytes { .. }
        | base::fact::FactValue::Number { .. }
        | base::fact::FactValue::Decimal { .. } => Ok(0),
    }
}
