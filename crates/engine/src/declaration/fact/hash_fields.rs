//! A fact declaration as the fields of a hash.

use super::choices::Choices;
use super::declaration::FactDeclaration;
use super::limits::Parts;
use crate::declaration::format::bits;
use base::leaf::Field;

impl FactDeclaration {
    /// The declaration as fields of a hash, in a fixed order: the attribute, the fact type, the low and the high limit, the
    /// format and the count of allowed values with each, each absent part named absent, and whether a start must state it.
    #[must_use]
    pub fn fields(&self) -> Vec<Field<'_>> {
        let (low, high) = self.limits.span();
        let mut fields = vec![Field::Id(self.attribute), Field::Int(self.limits.fact_type().number()), Field::Int(low), Field::Int(high)];
        match self.limits.parts() {
            Parts::Formatted(format, choices) => fields.extend([
                Field::Int(bits(format)),
                match choices {
                    Choices::Only(allowed) => Field::Bytes(Choices::encoded(allowed).into()),
                    Choices::Any => Field::Absent,
                },
            ]),
            Parts::Scaled(scale) => fields.extend([Field::Int(scale.digits()), Field::Absent]),
            Parts::Spanned => fields.extend([Field::Absent, Field::Absent]),
        }
        fields.push(Field::Int(self.required.number()));
        // The name is a field only when the declaration has one, so the hash of a declaration stated without a name is as it always was.
        if let Some(name) = &self.name {
            fields.push(Field::Text(name.as_str().into()));
        }
        fields
    }
}
