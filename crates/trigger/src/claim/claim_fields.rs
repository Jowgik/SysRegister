//! A claim as fields of its trigger's leaf.

use super::said::Claim;
use base::leaf::Field;

impl Claim {
    /// The claim's fields of its trigger's leaf, in their fixed order. Every field is named, with no rest pattern, so a
    /// field added to the claim does not compile until the leaf names it, as `cells` does.
    pub(crate) fn fields(&self) -> [Field<'_>; 7] {
        let Self { wall, id, origin, agent, action, payload, custom } = self;
        [Field::Id(*wall), Field::Id(*id), Field::Id(*origin), Field::Id(*agent), Field::Id(*action), Field::Leaf(*payload), custom.field()]
    }
}
