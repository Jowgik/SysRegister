//! A transaction's body as fields of its leaf.

use crate::body::Body;
use crate::outcome::Cause;
use base::leaf::Field;

impl<C: Cause> Body<C> {
    /// The fields in their fixed order, the kind and version the transaction is realized under (design.md 4.7), then the outcome and
    /// its cause last.
    pub(crate) fn fields(&self) -> Vec<Field<'_>> {
        // Every field named, with no rest pattern: a field added to the body does not compile until the leaf names it, as
        // the header's `cells` does.
        let Self { wall, id, trigger, reason, time, under, outcome } = self;
        let mut fields = vec![
            Field::Id(*wall),
            Field::Id(*id),
            Field::Id(*trigger),
            Field::Text(reason.into()),
            Field::Time(*time),
        ];
        fields.extend(under.fields());
        fields.extend(outcome.fields());
        fields
    }
}
