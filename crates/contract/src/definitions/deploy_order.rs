//! Puts the kinds in the order a deploy declares them.

use crate::definitions::compiled::Compiled;
use crate::definitions::declared::Declared;
use unit::shelf::Class as KindClass;

impl Compiled {
    /// The kinds in the order the deploy declares them and moves a wall to them: every Operation kind first, then the rest in the
    /// file's order, then every Trigger kind, so an operation's version is declared before a trigger whose call pins to it, and a
    /// wall's move to a trigger kind is judged when the kind it follows and the operation it calls are already in force there
    /// (`engine::timed::Timed::moved_under`).
    pub fn in_deploy_order(&self) -> impl Iterator<Item = &Declared> {
        let operations = self.kinds.iter().filter(|kind| kind.class() == KindClass::Operation);
        let rest = self.kinds.iter().filter(|kind| kind.class() != KindClass::Operation && kind.class() != KindClass::Trigger);
        let triggers = self.kinds.iter().filter(|kind| kind.class() == KindClass::Trigger);
        operations.chain(rest).chain(triggers)
    }
}
