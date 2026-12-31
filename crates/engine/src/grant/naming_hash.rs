//! What is named of a call, as fields of its command's hash.

use crate::grant::naming::Naming;
use base::refusal::Refusal as UnitRefusal;

/// The tag that stands before a call's lists in its command's hash.
const LISTS_TAG: &str = "call.lists";

impl Naming {
    /// The call as the fields of its command's hash: the kind's name and version, the claimed grant, each argument, each unit handed in
    /// and, when it gives one, each list with its items.
    pub(crate) fn fields(&self) -> Result<Vec<base::leaf::Field<'_>>, UnitRefusal> {
        use base::leaf::Field;
        let mut fields = vec![Field::Text(self.kind.name().into()), Field::Int(self.kind.version()), Field::Int(self.grant.number()), Field::count(self.arguments.facts().len())?];
        for (name, value) in self.arguments.facts() {
            fields.extend([Field::Text(name.as_str().into()), Field::Int(value.fact_type().number()), Field::Bytes(value.encode().into())]);
        }
        fields.push(Field::count(self.handed().len())?);
        for (parameter, unit) in self.handed() {
            fields.extend([Field::Text(parameter.as_str().into()), Field::Id(*unit)]);
        }
        // Only for a call that gives a list: any other hashes as it was signed before ADR 0018. The tag is a text where every other
        // command has the count of its readings, so the two are never one encoding.
        if !self.lists().is_empty() {
            fields.extend([Field::Text(LISTS_TAG.into()), Field::count(self.lists().len())?]);
            for (parameter, items) in self.lists() {
                fields.extend([Field::Text(parameter.as_str().into()), Field::count(items.len())?]);
                for item in items {
                    fields.push(Field::count(item.facts().len())?);
                    for (field, value) in item.facts() {
                        fields.extend([Field::Text(field.as_str().into()), Field::Int(value.fact_type().number()), Field::Bytes(value.encode().into())]);
                    }
                    fields.push(Field::count(item.units().len())?);
                    for (field, unit) in item.units() {
                        fields.extend([Field::Text(field.as_str().into()), Field::Id(*unit)]);
                    }
                }
            }
        }
        Ok(fields)
    }
}
