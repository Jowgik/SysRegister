//! A request as fields of a hash.

use super::asked::Asked;
use base::id::Uuid;
use base::leaf::Field;
use base::refusal::Refusal as UnitRefusal;

impl Asked {
    /// The request as the fields of a hash, in a fixed order: the count of its joins and leaves, each as its member's atom, its
    /// member, its node and whether it joins, then the count of the nodes it begins, each as its id, its facts as asked
    /// (`Ask::fields`), its members and the field `granted` gives for its id: what the engine holds the node to grant, or
    /// absent (`engine::grant`).
    ///
    /// # Errors
    /// `FieldTooLong` when a list is longer than 64 bits count.
    pub fn fields(&self, granted: impl Fn(Uuid) -> Field<'static>) -> Result<Vec<Field<'_>>, UnitRefusal> {
        let mut fields = vec![Field::count(self.drafts.len())?];
        for draft in &self.drafts {
            fields.extend([Field::Int(draft.member().atom().number()), Field::Id(draft.member().id()), Field::Id(draft.node()), draft.step().field()]);
        }
        fields.push(Field::count(self.begun.len())?);
        for node in &self.begun {
            fields.push(Field::Id(node.id));
            fields.push(Field::count(node.facts.len())?);
            for fact in &node.facts {
                fields.extend(fact.fields());
            }
            fields.push(Field::count(node.members.len())?);
            for member in &node.members {
                fields.extend([Field::Int(member.atom().number()), Field::Id(member.id())]);
            }
            fields.push(granted(node.id));
        }
        Ok(fields)
    }
}
