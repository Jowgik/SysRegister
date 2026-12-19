//! What the links of a mod do to those of its kind.

use crate::links::held::Links;
use crate::mods::{Change, Shifted, shift_by};
use base::fact::Need;
use std::collections::BTreeSet;

impl Links {
    /// What these links do to those of `base`: a link `base` lacks adds, and tightens when a start must name it; a link dropped
    /// tightens, as a start can no longer name it; a link whose target, node kind or need differs tightens and loosens.
    #[must_use]
    pub fn shift(&self, base: &Self) -> BTreeSet<Change> {
        let mut shift = shift_by([]);
        for (field, link) in self.each() {
            match base.of(field) {
                None => {
                    shift.make(Change::Adds);
                    if link.need == Need::Required {
                        shift.make(Change::Tightens);
                    }
                }
                Some(before) if before != link => {
                    shift.make(Change::Tightens);
                    shift.make(Change::Loosens);
                }
                Some(_same) => {}
            }
        }
        if base.each().any(|(field, _link)| self.of(field).is_none()) {
            shift.make(Change::Tightens);
        }
        shift
    }
}
