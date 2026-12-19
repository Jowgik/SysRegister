//! A source as fields of its trigger's leaf.

use super::by::By;
use super::caused::Caused;
use super::origin::Source;
use base::leaf::Field;

/// Names the encoding of a cause in a trigger's leaf, so it can never be read as another field.
const CAUSED_TAG: &str = "jowgik.trigger.caused.1";

impl Caused {
    /// The cause's fields of its trigger's leaf, in their fixed order: a tag, the kind and its version (`Pinned::fields`), the case
    /// of `by` by its source's one number (`Source::number`, given as `case`) and what the case holds (a due time on a node holds the time, then the node). Every
    /// field is named, with no rest pattern, so a field added does not compile until the leaf names it.
    fn fields(&self, case: i64) -> Vec<Field<'_>> {
        let Self { kind, by } = self;
        let [name, version] = kind.fields();
        let mut fields = vec![Field::Text(CAUSED_TAG.into()), name, version, Field::Int(case)];
        match by {
            By::Time(due) => fields.push(Field::Time(*due)),
            By::Act(act) => fields.push(Field::Id(*act)),
            By::TimeOn { due, node } => fields.extend([Field::Time(*due), Field::Id(*node)]),
            By::ActOn { act, unit } => fields.extend([Field::Id(*act), Field::Id(*unit)]),
        }
        fields
    }
}

impl Source {
    /// The source's fields of its trigger's leaf: a signed trigger's are the key and the signature, as they always were.
    pub(crate) fn fields(&self) -> Vec<Field<'_>> {
        match self {
            Self::Signed(proof) => vec![Field::Id(proof.key()), Field::Bytes(proof.signature().as_slice().into())],
            Self::Caused(caused) => caused.fields(self.number()),
        }
    }
}
