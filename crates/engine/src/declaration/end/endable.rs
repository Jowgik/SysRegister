//! A kind of declaration that stands until a new row ends it.

use super::declared::Declared;
use super::ended::Ended;
use super::ending::Ending;
use crate::declaration::Declarations;
use crate::declaration::refusal::Refusal;
use base::id::Uuid;
use std::collections::BTreeMap;

/// A kind of declaration that stands until a new row ends it: what the engine's one loop over a command's ends decides,
/// whichever kind it ends. Its rows are read once into the writer's memory (`crate::declared::Declared`).
pub trait Endable: Declared + Sized {
    /// The row that ends a declaration of this kind.
    type End: Ended + Clone;
    /// The row whose existence in the wall means the declaration is in use.
    type Used;
    /// The refusal of an end of a declaration in use.
    const IN_USE: Refusal;
    /// The refusal of a second declaration that stands for what one already stands for.
    const REPEATED: Refusal;

    /// What a standing declaration of this kind stands for: the attribute or the measure it declares. One stands for it at a time.
    fn key(&self) -> Uuid;

    /// The end `made`'s transaction states at its next line of the declaration `ending` names, among the declaration the
    /// engine read at that place (`declared`), the ends it read that name it (`ended`) and the rows of the wall that use it
    /// (`used`): an end is made only of a declaration that exists, stands and no unit uses.
    ///
    /// # Errors
    /// `DeclarationUnknown` when no row of `declared` is the one named; `DeclarationEnded` when an end read or made by this
    /// transaction names it already; `IN_USE` when a row of `used` is there; the record unit's `LineOverflow`.
    fn end(made: &mut Declarations, ending: &Ending, declared: Option<&Self>, ended: &BTreeMap<Ending, Self::End>, used: &[Self::Used]) -> Result<(), Refusal>;

    /// Whether this declaration stands: no end of `ended` names it.
    #[must_use]
    fn stands(&self, ended: &BTreeMap<Ending, Self::End>) -> bool {
        ended.get(&Ending::of(self)).is_none_or(|end| end.wall() != self.wall())
    }

    /// The declarations of `wall` among `declared` that stand, those no end of `ended` names, keyed by what each stands for (`key`),
    /// so a reader asks for one by its key and never searches.
    ///
    /// # Errors
    /// `REPEATED` when two that stand are for the same key: the declare check refuses a second, so the rows read are not the wall's.
    fn standing(wall: Uuid, declared: Vec<Self>, ended: &BTreeMap<Ending, Self::End>) -> Result<BTreeMap<Uuid, Self>, Refusal> {
        let mut keyed = BTreeMap::new();
        for row in declared.into_iter().filter(|row| row.wall() == wall && row.stands(ended)) {
            if keyed.insert(row.key(), row).is_some() {
                return Err(Self::REPEATED);
            }
        }
        Ok(keyed)
    }
}
