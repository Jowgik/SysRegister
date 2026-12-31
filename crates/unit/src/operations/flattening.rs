//! A call of a chain flattened to its parts.

use crate::operations::arguments::Arguments;
use crate::operations::asks::Asks;
use crate::operations::bound::Bound;
use crate::operations::chain::Chain;
use crate::operations::flat::Flat;
use crate::operations::frame::Frame;
use crate::operations::joins::Joins;
use crate::operations::kind::Operation;
use crate::operations::node_name::NodeName;
use crate::operations::part::Part;
use crate::operations::step::{Action, Once, Step};
use crate::refusal::Refusal;
use record::refusal::Refusal as RecordRefusal;
use std::collections::BTreeSet;

/// The parts of a call made so far, with the kinds it has called and how many scopes it has opened.
#[derive(Debug)]
pub struct Flattening<'a> {
    chain: &'a Chain<'a>,
    parts: Vec<Part>,
    nested: BTreeSet<&'a str>,
    scopes: usize,
}

impl Once {
    /// What the step does in the call `frame` is of: its action, or nothing when its guard's parameter is not given.
    fn runs(&self, frame: &Frame<'_>) -> Option<&Action> {
        match self {
            Self::Always(action) => Some(action),
            Self::When { parameter, action } => frame.gives(parameter).then_some(action),
        }
    }
}

impl<'a> Flattening<'a> {
    /// What `steps` ask in the call `frame` is of, counted before any part is made.
    fn asks_of(&self, steps: &'a [Once], frame: &Frame<'a>) -> Result<Asks, Refusal> {
        let mut asked = Asks::NOTHING;
        for once in steps {
            asked = asked.plus(&match once.runs(frame) {
                Some(Action::Primitive(bound)) => Asks::of(bound),
                Some(Action::Call(nested)) => {
                    let callee = self.chain.callee(nested.operation())?;
                    self.asks(callee, &frame.below(callee, nested, 0)?)?
                }
                None => Asks::NOTHING,
            })?;
        }
        Ok(asked)
    }

    /// What the steps of `operation` ask in the call `frame` is of. Every item of a list asks the same: a guard reads only which
    /// optional parameters are given, and an item's fields are always all given, so one item is counted and the count multiplied.
    fn asks(&self, operation: &'a Operation, frame: &Frame<'a>) -> Result<Asks, Refusal> {
        let mut asked = Asks::NOTHING;
        for step in operation.steps() {
            let more = match step {
                Step::Once(_) => self.asks_of(step.inner(), frame)?,
                Step::Each { list, steps } => {
                    let items = frame.list(list)?;
                    match items.first() {
                        Some(first) => self.asks_of(steps, &frame.on(first, 0))?.times(items.len())?,
                        None => Asks::NOTHING,
                    }
                }
            };
            asked = asked.plus(&more)?;
        }
        Ok(asked)
    }

    /// The next scope: no two items and no two nested calls share one, so a name one of them makes is never read as another's.
    ///
    /// # Errors
    /// The record unit's `CountOverflow` when the scopes opened are as many as a `usize` counts: one more would share a scope.
    fn opened(&mut self) -> Result<usize, Refusal> {
        self.scopes = self.scopes.checked_add(1).ok_or(RecordRefusal::CountOverflow)?;
        Ok(self.scopes)
    }

    /// The parts of every step of `operation`, in order.
    fn run(&mut self, operation: &'a Operation, frame: &mut Frame<'a>) -> Result<(), Refusal> {
        for step in operation.steps() {
            match step {
                Step::Once(once) => self.once(once, frame)?,
                Step::Each { list, steps } => {
                    for item in frame.list(list)? {
                        let before = self.parts.len();
                        let mut each = frame.on(item, self.opened()?);
                        for once in steps {
                            self.once(once, &mut each)?;
                        }
                        // Every item asks the same (`asks`): when one makes no part, none does, so a long list of steps not run is not
                        // walked.
                        if self.parts.len() == before {
                            break;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// The parts of a step that runs at most once.
    fn once(&mut self, once: &'a Once, frame: &mut Frame<'a>) -> Result<(), Refusal> {
        match once.runs(frame) {
            Some(Action::Primitive(bound)) => {
                let part = Self::part(bound, frame)?;
                self.parts.push(part);
                Ok(())
            }
            Some(Action::Call(nested)) => {
                let callee = self.chain.callee(nested.operation())?;
                let _new = self.nested.insert(nested.operation());
                let mut below = frame.below(callee, nested, self.opened()?)?;
                self.run(callee, &mut below)
            }
            None => Ok(()),
        }
    }

    /// The part a primitive step is, each parameter replaced by the value given for it.
    fn part(bound: &'a Bound, frame: &mut Frame<'a>) -> Result<Part, Refusal> {
        Ok(match bound {
            Bound::Start { unit, kind, facts } => {
                frame.makes(unit);
                Part::Start { scope: frame.scope(), unit: unit.clone(), kind: kind.clone(), facts: frame.stated(facts)? }
            }
            Bound::Join { node, kind, members, facts } => {
                let members = members.iter().map(|member| frame.place(member)).collect::<Result<Vec<_>, _>>()?;
                match node {
                    NodeName::Named(name) => frame.begins(name),
                    NodeName::Unnamed => {}
                }
                Part::Join { into: Joins::Begun { scope: frame.scope(), node: node.clone(), kind: kind.clone(), facts: frame.stated(facts)? }, members }
            }
            Bound::JoinInto { node, members } => {
                Part::Join { into: Joins::Standing(frame.unit(node)?), members: members.iter().map(|member| frame.place(member)).collect::<Result<Vec<_>, _>>()? }
            }
            Bound::Path { measure, amount, from, to } => Part::Path { measure: *measure, minor: frame.minor(amount)?, from: frame.place(from)?, to: frame.place(to)? },
            Bound::State { unit, facts } => Part::State { unit: frame.place(unit)?, facts: frame.stated(facts)? },
            Bound::Retract { unit, facts } => Part::Retract { unit: frame.place(unit)?, facts: frame.stated(facts)? },
            Bound::Leave { unit, node } => Part::Leave { unit: frame.place(unit)?, scope: frame.node(node)?, node: node.clone() },
        })
    }
}

impl Chain<'_> {
    /// A call: its arguments held to the parameters of the kind called, and its expansion flattened to its parts, each step's parts
    /// with its parameters replaced by the values given, in the order of the steps, a nested call's parts where its step stands.
    /// Nothing else enters an expansion, so the same declarations and the same arguments always make the same parts. A unit's id is
    /// only named here; that it is a unit of the wall, of its kind and the caller's to act for is the writer's to check.
    ///
    /// The whole expansion is counted before any part of it is made, so one over the ceiling of an act is refused whole.
    ///
    /// # Errors
    /// `ArgumentUnknown` for an argument no parameter declares or one given twice, `ArgumentMissing`, `ArgumentTypeWrong`,
    /// `ItemTypeWrong`; the act's own refusal of paths, facts, memberships or starts over its ceiling.
    pub fn call(&self, arguments: &Arguments) -> Result<Flat, Refusal> {
        let mut frame = Frame::root(self.root, arguments)?;
        let mut flattening = Flattening { chain: self, parts: Vec::new(), nested: BTreeSet::new(), scopes: 0 };
        let _within = flattening.asks(self.root, &frame)?.within()?;
        flattening.run(self.root, &mut frame)?;
        let nested = flattening.nested.iter().map(|name| (*name).to_owned()).collect();
        let mut grants = BTreeSet::from([self.root.grant()]);
        // A kind whose calls all have the same steps needs its one grant (design.md 4.5); any other needs the grant of each primitive its
        // call expands to and of each operation kind called on the way (ADR 0018), none standing in for another.
        if !self.root.fixed() {
            grants.extend(flattening.parts.iter().flat_map(Part::needs).cloned());
            for name in &flattening.nested {
                let _new = grants.insert(self.callee(name)?.grant());
            }
        }
        Ok(Flat { parts: flattening.parts, grants, nested })
    }
}
