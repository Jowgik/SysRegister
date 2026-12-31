//! The facets as the bytes of a kind's body.

use crate::records::business_date::BusinessDate;
use crate::records::facets::Facets;
use crate::records::sensitivity::Sensitivity;
use crate::refusal::Refusal;
use crate::rules::Rules;
use crate::unique::UniqueKey;
use base::codec::{Put, Take};
use std::collections::{BTreeMap, BTreeSet};

impl Facets {
    /// The facets as tokens, the rules apart: the state attribute, the first state, each fact with its mark, and each state a step
    /// leaves with the states it reaches.
    pub(crate) fn put(&self, out: &mut Vec<u8>) {
        out.id(self.state);
        out.text(&self.first);
        out.count(self.attributes.len());
        for (attribute, mark) in &self.attributes {
            out.id(*attribute);
            out.number(mark.number());
        }
        match self.business_date {
            BusinessDate::Unmarked => out.yes_no(false),
            BusinessDate::Marked(attribute) => {
                out.yes_no(true);
                out.id(attribute);
            }
        }
        out.count(self.unique.len());
        for key in &self.unique {
            key.put(out);
        }
        let leaving: Vec<(&String, &BTreeSet<String>)> = self.steps.iter().filter(|(_from, reached)| !reached.is_empty()).collect();
        out.count(leaving.len());
        for (from, reached) in leaving {
            out.text(from);
            out.count(reached.len());
            for to in reached {
                out.text(to);
            }
        }
    }

    /// The facets read back, as `put` wrote them: through `new`, `with` and `then`, the doors a declared kind goes through, so a
    /// stored kind is held to what a declared one is. The steps are declared from the first state outward, each state's steps
    /// once the state is reached; a step that leaves a state no step reaches is refused, as `then` refuses it.
    pub(crate) fn get<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal> {
        let state = input.id()?;
        let first = input.text()?;
        let count = input.count()?;
        let mut marked = BTreeMap::new();
        for _each in 0..count {
            if marked.insert(input.id()?, Sensitivity::taken::<T>(input.number()?)?).is_some() {
                return Err(Refusal::AttributeRepeated);
            }
        }
        let state_mark = marked.remove(&state).ok_or(Refusal::BodyMalformed)?;
        let mut facets = Self::new(state, first, state_mark)?;
        for (attribute, mark) in marked {
            facets.with(attribute, mark)?;
        }
        if input.yes_no()? {
            facets.mark_business_date(input.id()?)?;
        }
        let unique = input.count()?;
        for _each in 0..unique {
            facets.unique_key(UniqueKey::get(input)?)?;
        }
        let froms = input.count()?;
        let mut read: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for _each in 0..froms {
            let from = input.text()?.to_owned();
            let reached_count = input.count()?;
            let mut reached = BTreeSet::new();
            for _to in 0..reached_count {
                if !reached.insert(input.text()?.to_owned()) {
                    return Err(Refusal::StepRepeated);
                }
            }
            if read.insert(from, reached).is_some() {
                return Err(Refusal::StepRepeated);
            }
        }
        let mut next = vec![facets.first.clone()];
        while let Some(from) = next.pop() {
            if let Some(reached) = read.remove(&from) {
                for to in reached {
                    facets.then(&from, &to)?;
                    next.push(to);
                }
            }
        }
        if read.is_empty() { Ok(facets) } else { Err(Refusal::StateUnknown) }
    }

    /// The rules read back from the trailer of a body, each through `ruled`, the door a declared rule goes through.
    pub(crate) fn get_rules<'a, T: Take<'a>>(&mut self, input: &mut T) -> Result<(), Refusal> {
        Rules::get(input, |rule| self.ruled(rule))
    }

    /// The fixed facts and final states as the extension trailer of a body: nothing when the kind marks neither, so a kind that
    /// uses neither writes the bytes it always wrote. Otherwise the marker count zero, then the fixed attributes and the final
    /// states, each in its own count.
    pub(crate) fn put_marks(&self, out: &mut Vec<u8>) {
        if self.fixed.is_empty() && self.final_states.is_empty() {
            return;
        }
        out.count(0);
        out.count(self.fixed.len());
        for attribute in &self.fixed {
            out.id(*attribute);
        }
        out.count(self.final_states.len());
        for state in &self.final_states {
            out.text(state);
        }
    }

    /// The extension trailer `put_marks` wrote, read back through the doors a declared mark goes through.
    ///
    /// # Errors
    /// The codec's refusal of a malformed body; `AttributeNotInKind` for a fixed attribute the kind does not describe; `StateUnknown` for a
    /// final state the kind does not name; `FinalStateReopened` for a final state with an outgoing step.
    pub(crate) fn get_marks<'a, T: Take<'a>>(&mut self, input: &mut T) -> Result<(), Refusal> {
        let fixed = input.count()?;
        for _each in 0..fixed {
            self.fixed(input.id()?)?;
        }
        let finals = input.count()?;
        if fixed == 0 && finals == 0 {
            return Err(Refusal::from(T::malformed()));
        }
        for _each in 0..finals {
            let state = input.text()?.to_owned();
            self.settled(&state)?;
        }
        if input.ended() { Ok(()) } else { Err(Refusal::from(T::malformed())) }
    }
}
