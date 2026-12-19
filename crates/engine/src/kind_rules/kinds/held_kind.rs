//! Reads and judges by a held kind version of any class.

use crate::kind_rules::kinds::began::Began;
use crate::kind_rules::kinds::held::Held;
use crate::kind_rules::kinds::stating::Stating;
use crate::kind_rules::kinds::subject::Subject;
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use operators::rule::{Context, NodeMember};
use record::start::Under;
use unit::access::Access;
use unit::records::{Describes, Sensitivity, Stateful};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::{Class, Stored};
use unit::transactions::Part;

/// The engine's reads of a held kind version (`Held`): its one implementor is `Held`.
pub trait HeldKind {
    /// The kind version an act declared by its class number, name, version and body bytes, the body parsed by its class's own body
    /// (`Stored::of`, the one reader of a class number).
    ///
    /// # Errors
    /// `Rule::Unit` with the refusal of the class number or of the body, whole, each with its own code: `ClassUnknown` for a class no body has,
    /// `BodyMalformed` (JG1200) for a body its class does not read, the class's own refusal for one that reads and breaks its design.
    fn stored(class: i64, name: &str, version: i64, body: &[u8]) -> Result<Self, Rule> where Self: Sized;

    /// The kind's name.
    #[must_use]
    fn name(&self) -> &str;

    /// Whether an act that enters by a primitive (a start, a stated fact, a retraction, a join or a leave) may change the kind's units,
    /// or its nodes and their members, as the kind states its access (design.md 4.4): an open kind admits it, a closed one is changed
    /// only through an operation the act calls. A kind that has no units to change, an operation, a transaction or a trigger kind, is
    /// changed by no primitive, so it refuses none.
    ///
    /// # Errors
    /// `ClosedKindCalledDirect` for a closed kind.
    fn primitive(&self) -> Result<(), Rule>;

    /// The kind's body as its class's codec writes it (`Version::encoded`).
    #[must_use]
    fn encoded(&self) -> Vec<u8>;

    /// The kind's version.
    #[must_use]
    fn version(&self) -> i64;

    /// What a unit or a node made under this kind version is realized under: its name and its version, as the record atom holds
    /// them (`record::start::Under`). The one place a held kind is pinned.
    ///
    /// # Errors
    /// The record atom's refusal of the name or the version, whole (`Rule::from`).
    fn under(&self) -> Result<Under, Rule>;

    /// Every attribute the version names, in order: the attributes of the facts of its units or nodes, the state attribute among them. A wall
    /// holds the version only when its declarations stand for each of them (`Carried`'s doors, JG056). An operation kind names
    /// its parameters by name and a transaction kind names effects, so neither names an attribute.
    #[must_use]
    fn named_attributes(&self) -> Vec<Uuid>;

    /// Whether the fact of `attribute` carries personal data, when this kind describes it: the mark the kind's body gives it
    /// (design.md section 10). The one read the write path uses to seal a personal value.
    #[must_use]
    fn mark(&self, attribute: Uuid) -> Option<Sensitivity>;

    /// The checks the kind owns, for what the act did to its instances: the one door the judge calls for every kind and for
    /// every subject, so a kind's own checks are the kind's and the judge adds none. A subject the kind has no use for, a node
    /// for a kind that is not a membership kind or a unit for a membership kind's node count, is a kind of a class the use does
    /// not fit.
    ///
    /// - Entity, unit: the facts it states are ones it describes, a start states the kind's first state, and every rule it
    ///   declares holds.
    /// - Agent, unit: the same as an entity's: a start states the kind's first state.
    /// - Operation, unit: every time guard holds against the act's time, the unit's facts among what the guards read.
    /// - Transaction, unit: the act is applied whole or refused whole, with a reason, at least one part and only the effects
    ///   the kind allows (`Transaction::decide`).
    /// - Operation, stated: the facts the act's action states are ones the operation kind it calls describes.
    /// - Transaction, stated: the facts the act's transaction states are ones the transaction kind it names describes.
    /// - Membership, nodes: the facts a node states are ones the kind describes, the nodes after the act settle under the kind's
    ///   count, pair and duplicate rules, and each node the act touches holds the kind's rules over a node and its members.
    ///
    /// # Errors
    /// The kind's own refusal of the first check that fails, as `Rule::Unit`, or `UnitOfNoKindInForce` for a subject the kind's
    /// class does not fit.
    fn checks(&self, subject: &Subject<'_>, time: i64) -> Result<(), Rule>;

    /// Whether the kind names the step from the state `from` to the state `to`. An entity or an agent answers by its own step rule
    /// (`moves`); a membership kind names a node's states and no step between them, and a kind with no state names none.
    ///
    /// # Errors
    /// `StateStepNotAllowed` for a step the kind does not name: an entity's or agent's move its kind refuses (a state it does not
    /// name, or a transition it does not name), a membership kind's state it does not name, or a kind with no state.
    fn step(&self, from: &str, to: &str) -> Result<(), Rule>;

    /// The class of the kind, as the unit crate numbers it once (`Class`).
    #[must_use]
    fn class(&self) -> Class;
}

impl HeldKind for Held {
    fn stored(class: i64, name: &str, version: i64, body: &[u8]) -> Result<Self, Rule> {
        // The one reader of a class number builds every class of the enum, trigger included: a trigger kind is a held kind. The
        // carried rule that refuses a trigger kind is `carried::version_of`'s, the one reader of a carried version.
        Stored::of(class, name, version, body).map_err(Rule::Unit)
    }

    fn name(&self) -> &str {
        match self {
            Self::Agent(kind) => kind.name(),
            Self::Entity(kind) => kind.name(),
            Self::Membership(kind) => kind.name(),
            Self::Operation(kind) => kind.name(),
            Self::Transaction(kind) => kind.name(),
            Self::Trigger(kind) => kind.name(),
        }
    }

    fn primitive(&self) -> Result<(), Rule> {
        let access = match self {
            Self::Agent(kind) => kind.body().access(),
            Self::Entity(kind) => kind.body().access(),
            Self::Membership(kind) => kind.body().access(),
            Self::Operation(_) | Self::Transaction(_) | Self::Trigger(_) => return Ok(()),
        };
        match access {
            Access::Closed => Err(Rule::ClosedKindCalledDirect),
            Access::Open => Ok(()),
        }
    }

    fn encoded(&self) -> Vec<u8> {
        match self {
            Self::Agent(kind) => kind.encoded(),
            Self::Entity(kind) => kind.encoded(),
            Self::Membership(kind) => kind.encoded(),
            Self::Operation(kind) => kind.encoded(),
            Self::Transaction(kind) => kind.encoded(),
            Self::Trigger(kind) => kind.encoded(),
        }
    }

    fn version(&self) -> i64 {
        match self {
            Self::Agent(kind) => kind.version(),
            Self::Entity(kind) => kind.version(),
            Self::Membership(kind) => kind.version(),
            Self::Operation(kind) => kind.version(),
            Self::Transaction(kind) => kind.version(),
            Self::Trigger(kind) => kind.version(),
        }
    }

    fn under(&self) -> Result<Under, Rule> {
        Under::of(self.name(), self.version()).map_err(Rule::from)
    }

    fn named_attributes(&self) -> Vec<Uuid> {
        match self {
            Self::Entity(kind) => kind.body().attributes().collect(),
            Self::Agent(kind) => kind.body().attributes().collect(),
            Self::Membership(kind) => kind.body().attributes().collect(),
            Self::Operation(kind) => kind.body().attributes().collect(),
            Self::Transaction(kind) => kind.body().attributes().collect(),
            Self::Trigger(kind) => kind.body().attributes().collect(),
        }
    }

    fn mark(&self, attribute: Uuid) -> Option<Sensitivity> {
        match self {
            Self::Entity(kind) => kind.body().mark(attribute),
            Self::Agent(kind) => kind.body().mark(attribute),
            Self::Membership(kind) => kind.body().mark(attribute),
            Self::Operation(kind) => kind.body().mark(attribute),
            Self::Transaction(kind) => kind.body().mark(attribute),
            Self::Trigger(kind) => kind.body().mark(attribute),
        }
    }

    fn checks(&self, subject: &Subject<'_>, time: i64) -> Result<(), Rule> {
        match (self, subject) {
            (Self::Entity(kind), Subject::Unit { unit, facts, began, acting }) => {
                match began {
                    Began::Started => kind.body().begins(facts),
                    Began::Changed => kind.body().describes(facts.keys()),
                }
                .map_err(Rule::Unit)?;
                let stated = Subject::stated(facts);
                kind.body().judged(&acting.given(*unit, Subject::context(*unit, &stated, time)?)).map_err(Rule::Unit)
            }
            (Self::Agent(kind), Subject::Unit { unit, facts, began, acting }) => {
                match began {
                    Began::Started => kind.body().begins(facts),
                    Began::Changed => kind.body().describes(facts.keys()),
                }
                .map_err(Rule::Unit)?;
                let stated = Subject::stated(facts);
                kind.body().judged(&acting.given(*unit, Subject::context(*unit, &stated, time)?)).map_err(Rule::Unit)
            }
            (Self::Operation(kind), Subject::Unit { unit, facts, .. }) => {
                let stated = Subject::stated(facts);
                kind.body().guarded(&Subject::context(*unit, &stated, time)?).map_err(Rule::Unit)
            }
            (Self::Transaction(kind), Subject::Unit { acting, .. } | Subject::Effects { acting }) => {
                let parts: Vec<Part> = acting.effects().iter().map(|effect| Part::admitted(effect.clone())).collect();
                kind.body().decide(acting.reason(), &parts).map_err(Rule::Unit)
            }
            (Self::Operation(kind), Subject::NoUnit) => kind.body().guarded(&Context::of_no_unit(time).map_err(KindRefusal::from).map_err(Rule::Unit)?).map_err(Rule::Unit),
            (Self::Agent(_) | Self::Entity(_) | Self::Membership(_) | Self::Transaction(_) | Self::Trigger(_), Subject::NoUnit) => Err(Rule::UnitOfNoKindInForce),
            (Self::Membership(_), Subject::Unit { .. }) => Ok(()),
            (Self::Trigger(_), Subject::Unit { .. }) => Err(Rule::UnitOfNoKindInForce),
            (Self::Agent(_) | Self::Entity(_) | Self::Membership(_) | Self::Operation(_) | Self::Trigger(_), Subject::Effects { .. }) => Err(Rule::UnitOfNoKindInForce),
            (Self::Membership(kind), Subject::Nodes(block)) => {
                for seen in block.seen().values() {
                    let stated: Vec<Uuid> = seen.facts().iter().map(|fact| fact.attribute()).collect();
                    kind.body().describes(&stated).map_err(Rule::Unit)?;
                }
                kind.body().admits(block.held()).map_err(Rule::Unit)?;
                for seen in block.seen().values() {
                    for member in seen.members() {
                        kind.body().admits_kind(member.kind()).map_err(Rule::Unit)?;
                    }
                }
                for (node, seen) in block.seen() {
                    let members: Vec<NodeMember<'_>> = seen.members().iter().map(|member| NodeMember::of(member.id(), member.kind(), member.state(), member.facts())).collect();
                    kind.body().judged(*node, seen.facts(), &members, time).map_err(Rule::Unit)?;
                }
                Ok(())
            }
            (Self::Agent(_) | Self::Entity(_) | Self::Operation(_) | Self::Transaction(_) | Self::Trigger(_), Subject::Nodes(_)) => Err(Rule::UnitOfNoKindInForce),
            (Self::Operation(kind), Subject::Stated { stating: Stating::Action, attributes }) => kind.body().describes(attributes.iter()).map_err(Rule::Unit),
            (Self::Transaction(kind), Subject::Stated { stating: Stating::Transaction, attributes }) => kind.body().describes(attributes.iter()).map_err(Rule::Unit),
            (Self::Trigger(kind), Subject::Stated { stating: Stating::Trigger, attributes }) => kind.body().describes(attributes.iter()).map_err(Rule::Unit),
            (Self::Operation(_), Subject::Stated { stating: Stating::Transaction | Stating::Trigger, .. })
            | (Self::Transaction(_), Subject::Stated { stating: Stating::Action | Stating::Trigger, .. })
            | (Self::Trigger(_), Subject::Stated { stating: Stating::Action | Stating::Transaction, .. })
            | (Self::Agent(_) | Self::Entity(_) | Self::Membership(_), Subject::Stated { .. }) => Err(Rule::UnitOfNoKindInForce),
        }
    }

    fn step(&self, from: &str, to: &str) -> Result<(), Rule> {
        match self {
            Self::Entity(kind) => kind.body().moves(from, to).map_err(|_refused| Rule::StateStepNotAllowed),
            Self::Agent(kind) => kind.body().moves(from, to).map_err(|_refused| Rule::StateStepNotAllowed),
            Self::Membership(kind) if kind.body().names_node_state(from) && kind.body().names_node_state(to) => Ok(()),
            Self::Membership(_) | Self::Operation(_) | Self::Transaction(_) | Self::Trigger(_) => Err(Rule::StateStepNotAllowed),
        }
    }

    fn class(&self) -> Class {
        match self {
            Self::Agent(_) => Class::Agent,
            Self::Entity(_) => Class::Entity,
            Self::Membership(_) => Class::Membership,
            Self::Operation(_) => Class::Operation,
            Self::Transaction(_) => Class::Transaction,
            Self::Trigger(_) => Class::Trigger,
        }
    }
}
