//! An entity as the body of a kind version.

use crate::access::Access;
use crate::links::Links;
use crate::records::entity::Entity;
use crate::records::facets::Facets;
use crate::records::valued::{Valued, ValuedCase};
use crate::refusal::Refusal;
use crate::shelf::{Body, Class};
use base::codec::{Part, Put, Take};
use record::value::Sides;
use std::collections::BTreeSet;

impl Body for Entity {
    const CLASS: Class = Class::Entity;

    fn put(&self, out: &mut Vec<u8>) {
        out.number(self.access.number());
        self.facets.put(out);
        out.number(self.value.number());
        match &self.value {
            Valued::Undeclared => {}
            Valued::Declared { measures, sides } => {
                out.count(measures.len());
                for measure in measures {
                    out.id(*measure);
                }
                sides.put(out);
            }
        }
        self.facets.rules().put(out);
        // The links come last and only when declared, so a kind that declares none writes the bytes it always wrote.
        self.facets.links.put(out);
        self.facets.put_marks(out);
    }

    /// Each act the kind names fits one act (ADR 0004; founder-rulings.md#atoms-and-units: a unit's facts come "across acts"): its
    /// start, each step and one move of value by one path are acts the `shelf` proofs show fit, at compile time. What is left to
    /// judge is the kind's own: it may hold value exactly when it declares a measure to hold it in.
    fn satisfiable(&self) -> Result<(), Refusal> {
        let parts_agree = match &self.value {
            Valued::Undeclared => true,
            Valued::Declared { measures, sides } => (*sides == Sides::closed()) == measures.is_empty(),
        };
        if parts_agree { Ok(()) } else { Err(Refusal::Unsatisfiable) }
    }

    fn get<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal> {
        let access = Access::from_number(input.number()?)?;
        let facets = Facets::get(input)?;
        let value = match ValuedCase::from_number(input.number()?)? {
            ValuedCase::Undeclared => Valued::Undeclared,
            ValuedCase::Declared => {
                let count = input.count()?;
                let mut measures = BTreeSet::new();
                for _each in 0..count {
                    if !measures.insert(input.id()?) {
                        return Err(Refusal::MeasureRepeated);
                    }
                }
                let sides = Sides::take(input)?;
                Valued::Declared { measures, sides }
            }
        };
        let mut record = Self { facets, value, access };
        record.facets.get_rules(input)?;
        let (links, extension) = Links::get(input)?;
        record.facets.links = links;
        if extension {
            record.facets.get_marks(input)?;
        }
        Ok(record)
    }
}
