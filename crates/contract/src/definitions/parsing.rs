//! Reads the definitions from the file's text.

use crate::definitions::atom_word::AtomWord;
use crate::definitions::kind_file::KindFile;
use crate::definitions::refused::Refused;
use crate::definitions::whole_file::Definitions;
use crate::definitions::{Fault, link_def};
use engine::declaration::fact::StatedLimits;
use std::collections::{BTreeMap, BTreeSet};
use unit::unique::Comparison;

impl Definitions {
    /// The definitions `text` holds, each part read into its type and the file held to what no type holds: a kind named once, a fact
    /// named once in a kind, a state that is a listed text fact, one fact one definition in every kind that names it.
    ///
    /// # Errors
    /// `NotJson` or `ShapeWrong` with the reader's line and words; `KindsEmpty`, `KindRepeated`, `FactRepeated`, `StateFactMissing`,
    /// `StateFactNotText`, `FactConflict` on the line of the name they name.
    pub fn parse(text: &str) -> Result<Self, Refused> {
        let mut file: Self = serde_json::from_str(text).map_err(|error| Refused::of_json(&error, text))?;
        if file.kinds.is_empty() {
            return Err(Refused::new(Fault::KindsEmpty, 1, "kinds").lined(text, &["kinds"]));
        }
        let mut named: BTreeSet<&str> = BTreeSet::new();
        let mut held: BTreeMap<&str, StatedLimits> = BTreeMap::new();
        for kind in &file.kinds {
            if !named.insert(kind.name.as_str()) {
                return Err(Refused::new(Fault::KindRepeated, 1, &format!("kinds.{}", kind.name)).lined_again(text, &[&kind.name]));
            }
            Self::held(kind, text, &mut held)?;
        }
        link_def::held(&file.kinds, text)?;
        let stated: BTreeMap<String, StatedLimits> = held.into_iter().map(|(name, limits)| (String::from(name), limits)).collect();
        file.stated = stated;
        Ok(file)
    }

    /// The facts of `kind` held to the file's rules, each fact's definition put in `held` by its name, refused when a kind before it
    /// named the same fact otherwise; the kind's state a listed text fact.
    fn held<'f>(kind: &'f KindFile, text: &str, held: &mut BTreeMap<&'f str, StatedLimits>) -> Result<(), Refused> {
        if let Some(field) = kind.misplaced() {
            return Err(Refused::new(Fault::ShapeWrong, 1, &format!("kinds.{}.{field}", kind.name)).lined(text, &[&kind.name, field]));
        }
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for fact in &kind.facts {
            let path = format!("kinds.{}.facts.{}", kind.name, fact.name);
            let line = |fault: Fault| Refused::new(fault, 1, &path).lined(text, &[&kind.name, &fact.name]);
            if !seen.insert(fact.name.as_str()) {
                return Err(Refused::new(Fault::FactRepeated, 1, &path).lined_again(text, &[&kind.name, &fact.name]));
            }
            // A unique fact is a kind property of a unit's fact (founder-rulings.md, 2026-11-26: "fact is also kind property"); its
            // comparison must be one the closed set names (founder-rulings.md, 2026-11-29, "B").
            if let Some(comparison) = &fact.unique {
                if kind.atom != AtomWord::Entity && kind.atom != AtomWord::Agent {
                    return Err(Refused::new(Fault::ShapeWrong, 1, &path).lined(text, &[&kind.name, &fact.name, "unique"]));
                }
                if Comparison::named(comparison).is_none() {
                    return Err(Refused::new(Fault::ComparisonUnknown, 1, &format!("{path}.unique")).lined(text, &[&kind.name, &fact.name, "unique"]));
                }
            }
            let stated = fact.stated();
            match held.get(fact.name.as_str()) {
                Some(earlier) if *earlier != stated => return Err(line(Fault::FactConflict)),
                Some(_same) => {}
                None => {
                    let _first = held.insert(fact.name.as_str(), stated);
                }
            }
        }
        // An operation kind holds no state and no facts of its own (design.md 4.1: its parameters, its grant, its expansion and the
        // attributes its steps may state), and a trigger kind holds no state either (design.md section 4: its origin and its facts),
        // so the state fact every other atom lists is no part of them.
        if kind.atom == AtomWord::Operation || kind.atom == AtomWord::Trigger {
            return Ok(());
        }
        let state = format!("kinds.{}.state", kind.name);
        match kind.state_fact() {
            None => Err(Refused::new(Fault::StateFactMissing, 1, &state).lined(text, &[&kind.name, "state"])),
            Some(fact) if !fact.limits.is_text() => Err(Refused::new(Fault::StateFactNotText, 1, &state).lined(text, &[&kind.name, "state"])),
            Some(_text) => Ok(()),
        }
    }
}
