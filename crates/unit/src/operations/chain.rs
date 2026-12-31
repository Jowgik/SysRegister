//! An operation kind with every operation kind its calls reach.

use crate::operations::asks::Asks;
use crate::operations::declaring::{Named, Over};
use crate::operations::kind::Operation;
use crate::operations::nested::Nested;
use crate::operations::parameter::Parameter;
use crate::operations::step::{Action, Once, Step};
use crate::refusal::Refusal;
use action::operation::Operation as Primitive;
use base::id::Uuid;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

/// The most calls one below another a chain holds: an operation kind that calls no other has depth 0. A kind whose calls go deeper is
/// refused when it is declared, `CallDepthOver`.
pub const DEPTH: usize = base::limits::CALL_DEPTH;

/// An operation kind with every operation kind its calls reach, each at the version the wall holds: made only by `Chain::of`, which
/// refuses a kind not held, a cycle, a depth over `DEPTH`, an argument the called kind's parameter does not take and an expansion no
/// act could carry. The one thing a call is expanded from (`Chain::call`), so no call of an unjudged chain can be expanded.
#[derive(Debug, Clone)]
pub struct Chain<'k> {
    pub(super) root: &'k Operation,
    pub(super) called: BTreeMap<&'k str, &'k Operation>,
}

/// Where a call's value comes from: an argument by its parameter, or the field of a list's items.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source<'k> {
    /// The argument of this parameter.
    Argument(&'k str),
    /// The field `field` of each item of the list `list`.
    Field {
        /// The list parameter.
        list: &'k str,
        /// The field.
        field: &'k str,
    },
}

/// What stands below and at one kind of a chain, once judged.
#[derive(Debug, Clone)]
pub struct Whole {
    depth: usize,
    asks: Asks,
    primitives: BTreeSet<Primitive>,
}

/// A chain as it is walked: the kinds from the root to the one read, and those judged.
#[derive(Debug)]
pub struct Walking<'k> {
    path: BTreeSet<&'k str>,
    judged: BTreeMap<&'k str, Whole>,
    called: BTreeMap<&'k str, &'k Operation>,
}

impl Operation {
    /// Each step that runs at most once where it stands, with the list its item is of.
    ///
    /// # Errors
    /// `EachNotOverList` for an `each` over no list, which the kind's own door (`varying`) refuses first.
    fn placed(&self) -> Result<Vec<(&Once, Over<'_>)>, Refusal> {
        let mut placed = Vec::with_capacity(self.expansion.len());
        for step in &self.expansion {
            let over = match step {
                Step::Once(_) => Over::Nothing,
                Step::Each { list, .. } => match self.parameters.get_key_value(list) {
                    Some((name, Parameter::List(fields))) => Over::List(name, fields),
                    Some((_, Parameter::Required(_) | Parameter::Optional(_))) | None => return Err(Refusal::EachNotOverList),
                },
            };
            placed.extend(step.inner().iter().map(|once| (once, over.clone())));
        }
        Ok(placed)
    }

    /// The call `nested`, a step `once` over `over`, gives the kind `callee` what each of its parameters takes.
    ///
    /// # Errors
    /// `ArgumentUnknown` for an argument `callee` declares no parameter for; `ArgumentMissing` for a parameter every call gives and this
    /// one does not; `ArgumentTypeWrong` for another type than the parameter's; `OptionalOutsideGuard` for an optional parameter given
    /// to one every call gives, its step not guarded by it; `ParameterUnknown` for a source not declared.
    fn matched(&self, once: &Once, over: &Over<'_>, nested: &Nested, callee: &Self) -> Result<(), Refusal> {
        if nested.arguments().keys().any(|parameter| !callee.parameters.contains_key(parameter)) {
            return Err(Refusal::ArgumentUnknown);
        }
        for (name, taken) in &callee.parameters {
            let source = match (nested.arguments().get(name), taken) {
                (Some(source), Parameter::Required(_) | Parameter::Optional(_) | Parameter::List(_)) => source,
                (None, Parameter::Optional(_)) => continue,
                (None, Parameter::Required(_) | Parameter::List(_)) => return Err(Refusal::ArgumentMissing),
            };
            let given = over.named(&self.parameters, source);
            let fits = match (taken, given) {
                (_, Named::Nothing) => return Err(Refusal::ParameterUnknown),
                (Parameter::List(fields), Named::Parameter(Parameter::List(given))) => fields == given,
                (Parameter::Required(wanted) | Parameter::Optional(wanted), Named::Field(_, given) | Named::Parameter(Parameter::Required(given)))
                | (Parameter::Optional(wanted), Named::Parameter(Parameter::Optional(given))) => wanted == given,
                (Parameter::Required(wanted), Named::Parameter(Parameter::Optional(given))) => {
                    let guarded = match once {
                        Once::When { parameter, .. } => parameter == source,
                        Once::Always(_) => false,
                    };
                    if !guarded {
                        return Err(Refusal::OptionalOutsideGuard);
                    }
                    wanted == given
                }
                (Parameter::List(_), Named::Field(..) | Named::Parameter(Parameter::Required(_) | Parameter::Optional(_)))
                | (Parameter::Required(_) | Parameter::Optional(_), Named::Parameter(Parameter::List(_))) => false,
            };
            if !fits {
                return Err(Refusal::ArgumentTypeWrong);
            }
        }
        Ok(())
    }
}

impl<'k> Walking<'k> {
    /// The kind `operation` with everything its calls reach, each kind read from `held`, judged.
    fn whole(&mut self, operation: &'k Operation, held: &impl Fn(&str) -> Option<&'k Operation>) -> Result<Whole, Refusal> {
        let mut whole = Whole { depth: 0, asks: Asks::NOTHING, primitives: BTreeSet::new() };
        for (once, over) in operation.placed()? {
            match once.action() {
                Action::Primitive(bound) => {
                    whole.asks = whole.asks.plus(&Asks::of(bound))?;
                    let _seen = whole.primitives.insert(bound.operation());
                }
                Action::Call(nested) => {
                    let Callee { operation: callee, whole: below } = self.callee(nested, held)?;
                    operation.matched(once, &over, nested, callee)?;
                    whole.asks = whole.asks.plus(&below.asks)?;
                    whole.depth = whole.depth.max(below.depth.checked_add(1).ok_or(Refusal::CallDepthOver)?);
                    whole.primitives.extend(below.primitives);
                }
            }
        }
        if whole.depth > DEPTH {
            return Err(Refusal::CallDepthOver);
        }
        if !whole.primitives.contains(&operation.grant) {
            return Err(Refusal::GrantNotInExpansion);
        }
        // Every guarded step and one item of each list together fit one act, as a kind's own steps do (`Body::satisfiable`): it also
        // bounds the calls a chain makes, so a kind that calls another many times over at every level is refused here, not walked.
        let _within = whole.asks.within()?;
        Ok(whole)
    }

    /// The kind `nested` calls, held by the wall, judged once however many steps call it.
    fn callee(&mut self, nested: &'k Nested, held: &impl Fn(&str) -> Option<&'k Operation>) -> Result<Callee<'k>, Refusal> {
        let name = nested.operation();
        if self.path.contains(name) {
            return Err(Refusal::CallCycle);
        }
        let operation = held(name).ok_or(Refusal::CalledNotHeld)?;
        if let Some(judged) = self.judged.get(name) {
            return Ok(Callee { operation, whole: judged.clone() });
        }
        let _entered = self.path.insert(name);
        let whole = self.whole(operation, held)?;
        let _left = self.path.remove(name);
        let _first = self.judged.insert(name, whole.clone());
        let _kept = self.called.insert(name, operation);
        Ok(Callee { operation, whole })
    }
}

/// An operation kind a step calls, judged (`Walking::callee`).
#[derive(Debug)]
pub struct Callee<'k> {
    operation: &'k Operation,
    /// What it comes to with everything its calls reach.
    whole: Whole,
}

impl<'k> Chain<'k> {
    /// The chain of `root`, each kind its calls name read from `held`: the operation kind the wall holds of a name, when it holds one. A
    /// cycle through `root` comes back to one of the kinds it calls, so it is found without the name of `root`.
    ///
    /// # Errors
    /// `CalledNotHeld` for a call of a kind `held` does not give; `CallCycle`; `CallDepthOver`; `ArgumentUnknown`, `ArgumentMissing`,
    /// `ArgumentTypeWrong` or `OptionalOutsideGuard` for a call that does not give the called kind what it takes; `GrantNotInExpansion`;
    /// the ceiling's own refusal of an expansion no act could carry.
    pub fn of(root: &'k Operation, held: impl Fn(&str) -> Option<&'k Operation>) -> Result<Self, Refusal> {
        let mut walking = Walking { path: BTreeSet::new(), judged: BTreeMap::new(), called: BTreeMap::new() };
        let _judged = walking.whole(root, &held)?;
        Ok(Self { root, called: walking.called })
    }

    /// The operation kind the chain's step calls by this name.
    ///
    /// # Errors
    /// `CalledNotHeld` for a name no step of the chain calls.
    pub(super) fn callee(&self, name: &str) -> Result<&'k Operation, Refusal> {
        self.called.get(name).copied().ok_or(Refusal::CalledNotHeld)
    }

    /// The attributes each value a call gives is stated under, followed through every nested call to the step that states it: what
    /// says which of a call's values is personal data.
    ///
    /// # Errors
    /// None of a chain, whose calls and sources `of` judged; the refusal of a name that is not there otherwise.
    pub fn stated(&self) -> Result<BTreeMap<Source<'k>, BTreeSet<Uuid>>, Refusal> {
        self.stated_by(self.root)
    }

    /// As `stated`, for the kind `operation` of the chain.
    fn stated_by(&self, operation: &'k Operation) -> Result<BTreeMap<Source<'k>, BTreeSet<Uuid>>, Refusal> {
        let mut stated: BTreeMap<Source<'k>, BTreeSet<Uuid>> = BTreeMap::new();
        let mut state = |source: Source<'k>, attributes: BTreeSet<Uuid>| match stated.entry(source) {
            Entry::Vacant(first) => {
                let _first = first.insert(attributes);
            }
            Entry::Occupied(mut earlier) => earlier.get_mut().extend(attributes),
        };
        for (once, over) in operation.placed()? {
            let source = |name: &'k str| match over.named(&operation.parameters, name) {
                Named::Field(list, _type) => Source::Field { list, field: name },
                Named::Parameter(_) | Named::Nothing => Source::Argument(name),
            };
            match once.action() {
                Action::Primitive(bound) => {
                    for (attribute, name) in bound.facts() {
                        state(source(name), BTreeSet::from([*attribute]));
                    }
                }
                Action::Call(nested) => {
                    for (inner, attributes) in self.stated_by(self.callee(nested.operation())?)? {
                        let (parameter, field) = match inner {
                            Source::Argument(parameter) => (parameter, None),
                            Source::Field { list, field } => (list, Some(field)),
                        };
                        let given = match nested.arguments().get(parameter) {
                            Some(given) => given.as_str(),
                            // An optional parameter of the called kind this call never gives.
                            None => continue,
                        };
                        let outer = match field {
                            Some(field) => Source::Field { list: given, field },
                            None => source(given),
                        };
                        state(outer, attributes);
                    }
                }
            }
        }
        Ok(stated)
    }
}
