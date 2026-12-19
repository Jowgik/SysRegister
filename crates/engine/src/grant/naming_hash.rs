//! What is named of a call, as fields of its command's hash.

use crate::grant::naming::Naming;
use base::refusal::Refusal as UnitRefusal;

impl Naming {
    /// The call as the fields of its command's hash: the kind's name and version, the claimed grant, and each argument.
    pub(crate) fn fields(&self) -> Result<Vec<base::leaf::Field<'_>>, UnitRefusal> {
        use base::leaf::Field;
        let mut fields = vec![Field::Text(self.kind.name().into()), Field::Int(self.kind.version()), Field::Int(self.grant.number()), Field::count(self.arguments.len())?];
        for (name, value) in &self.arguments {
            fields.extend([Field::Text(name.as_str().into()), Field::Int(value.fact_type().number()), Field::Bytes(value.encode().into())]);
        }
        fields.push(Field::count(self.units.len())?);
        for (parameter, unit) in &self.units {
            fields.extend([Field::Text(parameter.as_str().into()), Field::Id(*unit)]);
        }
        Ok(fields)
    }
}
