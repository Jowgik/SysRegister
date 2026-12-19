//! The scene every check of gate 7, Membership, stands on: a project wall that declares the kinds and a business wall that moves to
//! them (founder-rulings.md, 2026-11-18, "1. yes 2. whole version 3. yes"), the commands of a node's life (begin, join, leave,
//! state, state a fact, retract it) and of a member's (start, change), and the kinds the items judge. Words are generic (rule 30):
//! a `group` of `member`s.

use unit::records::Stateful;
use crate::common::{Lane, Sealed, World, denied, ok, shown};
use base::fact::{FactType, FactValue};
use std::sync::{Arc, Mutex};
use base::id::Uuid;
use engine::cause::Cause;
use engine::command::{ActFact, Changing, Command, Declare, FactAsk, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::kind_rules::carried::Carried;
use record::start::Under;
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::writer::{Clock, Writer};
use node::fact::Ask;
use node::link::Beginning;
use operators::rule::{Filter, Fold, Holder, Operand, Operator, Rule as NodeRule};
use operators::value::Value;
use base::id as attribute;
use record::fact::Stance;
use unit::membership::{Count, Direction, Membership, Stating};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Shelf, Version};
pub(crate) use fixture::carry::carry;

/// The name of the node kind.
pub(crate) const GROUP: &str = "group";
/// The name of the member kind.
pub(crate) const MEMBER: &str = "member";

/// The attributes the kinds and the nodes state: the state of both kinds, a node's text, a node's limit and a member's weight.
#[derive(Debug, Clone)]
pub(crate) struct Attrs {
    pub(crate) state: Uuid,
    pub(crate) label: Uuid,
    pub(crate) limit: Uuid,
    pub(crate) weight: Uuid,
    /// A text the wall declares and no node kind describes.
    pub(crate) extra: Uuid,
}

impl Attrs {
    /// The attributes of a world: its own attribute is the state of both kinds, so the founding act's agent kind and these kinds
    /// read their state alike.
    pub(crate) fn of(world: &World) -> Self {
        Self { state: world.attribute, label: attribute::issue(), limit: attribute::issue(), weight: attribute::issue(), extra: attribute::issue() }
    }
}

/// The member kind: states `a` and `b`, each reached from the other, and a weight.
pub(crate) fn member_kind(attrs: &Attrs) -> Result<Entity, String> {
    Entity::new(attrs.state, "a", Sensitivity::NotSensitive, unit::access::Access::Open)
        .and_then(|body| body.with(attrs.weight, Sensitivity::NotSensitive))
        .and_then(|body| body.then("a", "b"))
        .and_then(|body| body.then("b", "a"))
        .map_err(shown)
}

/// The node kind of the plain checks: node states `open` and `closed`, member states `a` and `b`, every count declared any, the
/// node facts `label` and `limit`, and the two optional connection rules as asked.
pub(crate) fn open_kind(attrs: &Attrs, pairs: bool, duplicates: bool) -> Result<Membership, String> {
    open_kind_with(attrs, pairs, duplicates, None)
}

/// As `open_kind`, the node fact `extra` declared too, marked sensitive.
pub(crate) fn sensitive_kind(attrs: &Attrs) -> Result<Membership, String> {
    open_kind_with(attrs, false, false, Some(Sensitivity::Sensitive))
}

fn open_kind_with(attrs: &Attrs, pairs: bool, duplicates: bool, extra: Option<Sensitivity>) -> Result<Membership, String> {
    let mut stating = Membership::stating(attrs.state, Sensitivity::NotSensitive, unit::access::Access::Open, &["open", "closed"], &["a", "b"], Direction::Flat)
        .and_then(|stating| stating.fact(attrs.label, Sensitivity::NotSensitive))
        .and_then(|stating| stating.fact(attrs.limit, Sensitivity::NotSensitive))
        .map_err(shown)?;
    if let Some(mark) = extra {
        stating = stating.fact(attrs.extra, mark).map_err(shown)?;
    }
    for node in ["open", "closed"] {
        for member in ["a", "b"] {
            stating = stating.rule(node, member, Count::any(), Count::any()).map_err(shown)?;
        }
    }
    let mut kind = stating.declared().map_err(shown)?;
    if pairs {
        kind = kind.pairs_once();
    }
    if duplicates {
        kind = kind.no_duplicate_nodes();
    }
    Ok(kind)
}

/// The node kind of the count checks: an open node holds at most two `a` members and an `a` member is in at most two open nodes; a
/// closed node holds at least one `a` member and at most one `b`; every other count is any.
pub(crate) fn counts_kind(attrs: &Attrs) -> Result<Membership, String> {
    Membership::stating(attrs.state, Sensitivity::NotSensitive, unit::access::Access::Open, &["open", "closed"], &["a", "b"], Direction::Flat)
        .and_then(|stating| stating.fact(attrs.label, Sensitivity::NotSensitive))
        .and_then(|stating| stating.rule("open", "a", Count::at_most(2), Count::at_most(2)))
        .and_then(|stating| stating.rule("open", "b", Count::any(), Count::any()))
        .and_then(|stating| stating.rule("closed", "a", Count::at_least(1), Count::any()))
        .and_then(|stating| stating.rule("closed", "b", Count::at_most(1), Count::any()))
        .and_then(Stating::declared)
        .map_err(shown)
}

/// The node kind of the rule checks: every count any, the node fact `limit` (marked `mark`), the rule that the weights of a node's
/// members sum to at most the node's limit, and the rule that a node holds at least one member.
pub(crate) fn rules_kind(attrs: &Attrs, mark: Sensitivity) -> Result<Membership, String> {
    let sum = Operand::Fold { function: Fold::Sum, attribute: attrs.weight, fact_type: FactType::Number, filter: Filter::all() };
    let limit = Operand::Fact { holder: Holder::Node, attribute: attrs.limit, fact_type: FactType::Number };
    let within = NodeRule::declared(sum, Operator::LessThanOrEqual, limit).map_err(shown)?;
    let held = NodeRule::declared(Operand::Count(Filter::all()), Operator::GreaterThanOrEqual, Operand::Constant(Value::fact(FactValue::number(1)))).map_err(shown)?;
    let mut stating = Membership::stating(attrs.state, Sensitivity::NotSensitive, unit::access::Access::Open, &["open", "closed"], &["a", "b"], Direction::Flat)
        .and_then(|stating| stating.fact(attrs.limit, mark))
        .map_err(shown)?;
    for node in ["open", "closed"] {
        for member in ["a", "b"] {
            stating = stating.rule(node, member, Count::any(), Count::any()).map_err(shown)?;
        }
    }
    stating.ruled(within).and_then(|stating| stating.ruled(held)).and_then(Stating::declared).map_err(shown)
}

/// The text a fact states.
pub(crate) fn text(stated: &str) -> Result<FactValue, String> {
    FactValue::text(stated).map_err(shown)
}

/// The membership kind version an act declared, read back by the one door the engine reads versions by (`Stored::of`).
pub(crate) fn stored_membership(class: i64, name: &str, version: i64, body: &[u8]) -> Result<Version<Membership>, String> {
    match unit::shelf::Stored::of(class, name, version, body) {
        Ok(unit::shelf::Stored::Membership(kind)) => Ok(kind),
        Ok(other) => Err(format!("a version of another class: {other:?}")),
        Err(failure) => Err(format!("{failure:?}")),
    }
}

/// The declaration of every attribute the kinds of this gate name: what the project declares, and what a `Covers` stands for.
fn attribute_declarations(attrs: &Attrs) -> Result<Vec<FactDeclaration>, String> {
    let mut all = vec![FactDeclaration::parse(&attrs.state.to_string(), &World::any_text()).map_err(shown)?];
    all.extend(declarations_beside_state(attrs)?);
    Ok(all)
}

/// The declaration of every attribute the kinds of this gate name beside the state, which the project's founding act declares as its
/// agent kind's state: what the project declares after its founding.
fn declarations_beside_state(attrs: &Attrs) -> Result<Vec<FactDeclaration>, String> {
    let words = World::any_text();
    let counts = StatedLimits::number(0, 1_000_000);
    Ok(vec![
        FactDeclaration::parse(&attrs.label.to_string(), &words).map_err(shown)?,
        FactDeclaration::parse(&attrs.limit.to_string(), &counts).map_err(shown)?,
        FactDeclaration::parse(&attrs.weight.to_string(), &counts).map_err(shown)?,
        FactDeclaration::parse(&attrs.extra.to_string(), &words).map_err(shown)?,
    ])
}

/// A wall of a business and the project that declared its kinds.
pub(crate) struct Scene {
    pub(crate) world: World,
    pub(crate) writer: Writer,
    pub(crate) attrs: Attrs,
    /// The project wall that declared the kinds.
    pub(crate) project: Uuid,
    /// The project wall as the value kinds are defined by.
    pub(crate) defines: fixture::ProjectWall,
    /// Every command applied on the wall after its founding, in order, each with what came of it: what a replay applies again.
    pub(crate) log: Arc<Mutex<Vec<(Command, Outcome)>>>,
    /// The versions of the node kind the project declared, in order.
    pub(crate) versions: Vec<Version<Membership>>,
    /// The project wall's own world and writer: the wall the kinds are declared on.
    pub(crate) project_world: World,
    pub(crate) project_writer: Writer,
    /// The project's sealed acts that declared the kind versions the wall may move to.
    pub(crate) sealed: Sealed,
    /// The engine the project and the wall are on.
    pub(crate) walls: Arc<engine::walls::Walls>,
}

/// The act that states `facts` as its action facts, whatever made them.
fn carry_facts(world: &World, facts: Vec<ActFact>) -> Result<Command, String> {
    let mut command = world.command("carries a kind version", Vec::new())?;
    for fact in facts {
        command = command.action_stating(fact);
    }
    Ok(command)
}

impl Scene {
    /// A project wall that declares the member kind and every version of the node kind `groups` holds, and a business wall of `world`
    /// that declares the attributes and moves to the member kind and to version `moved` of the node kind (counted from 1).
    pub(crate) async fn open(lane: &Lane, mut world: World, attrs: Attrs, groups: &[Membership], moved: usize) -> Result<Self, String> {
        let (project, pwriter, defines) = lane.found_project(world.project_world(), Clock::System).await?;
        // The project declares every attribute the kinds name, the act that carries a kind version being judged by them (JG056).
        let mut named = project.declaring("declares the attributes the kinds name")?;
        for declaration in declarations_beside_state(&attrs)? {
            named = named.declaring(Declare::Fact(declaration));
        }
        let covers = &attribute_declarations(&attrs)?;
        ok(pwriter.apply(named).await, "the project declares the attributes the kinds name")?;
        let (member_shelf, member) = Shelf::<Entity>::of(pwriter.wall()).declared(MEMBER, member_kind(&attrs)?).map_err(shown)?;
        let _unused = member_shelf;
        let sealed = Sealed::new();
        sealed.declared(&lane.walls, &pwriter, carry(&project, &defines.defines(&member, covers).map_err(shown)?)?, &member, "the project declares the member kind").await?;
        let mut shelf = Shelf::<Membership>::of(pwriter.wall());
        let mut versions: Vec<Version<Membership>> = Vec::new();
        for body in groups {
            let (next, version) = shelf.declared(GROUP, body.clone()).map_err(shown)?;
            shelf = next;
            sealed.declared(&lane.walls, &pwriter, carry(&project, &defines.defines(&version, covers).map_err(shown)?)?, &version, "the project declares a version of the node kind").await?;
            versions.push(version);
        }
        let writer = lane.found_under(&defines, &mut world, Clock::System).await?;
        let label = FactDeclaration::parse(&attrs.label.to_string(), &World::any_text()).map_err(shown)?;
        let numbers = StatedLimits::number(0, 1_000_000);
        let limit = FactDeclaration::parse(&attrs.limit.to_string(), &numbers).map_err(shown)?;
        let weight = FactDeclaration::parse(&attrs.weight.to_string(), &numbers).map_err(shown)?;
        let extra = FactDeclaration::parse(&attrs.extra.to_string(), &World::any_text()).map_err(shown)?;
        let declaring = world.bootstrap()?.declaring(Declare::Fact(label)).declaring(Declare::Fact(limit)).declaring(Declare::Fact(weight)).declaring(Declare::Fact(extra));
        let scene = Self { world, writer, attrs, project: pwriter.wall(), defines, log: Arc::new(Mutex::new(Vec::new())), versions: versions.clone(), project_world: project, project_writer: pwriter.clone(), sealed, walls: lane.walls.clone() };
        scene.applies(declaring.into(), "the wall declares its attributes").await?;
        scene.applies(carry(&scene.world, &Carried::moved(pwriter.wall(), &member, scene.sealed.of(&member)?, covers).map_err(shown)?)?, "the wall moves to the member kind").await?;
        let target = moved.checked_sub(1).and_then(|place| versions.get(place)).ok_or_else(|| format!("no version {moved} of the node kind"))?;
        scene.applies(carry(&scene.world, &Carried::moved(pwriter.wall(), target, scene.sealed.of(target)?, covers).map_err(shown)?)?, "the wall moves to the node kind").await?;
        Ok(scene)
    }

    /// `version` as the project carries it when it declares it, made from the proof of the declarations.
    pub(crate) fn declared<B: Body>(&self, version: &Version<B>) -> Result<Carried, String> {
        self.defines.defines(version, &attribute_declarations(&self.attrs)?).map_err(shown)
    }

    /// `version` as the wall carries it when it moves to it, made from the proof of the declarations.
    pub(crate) fn moved<B: Body>(&self, version: &Version<B>) -> Result<Carried, String> {
        Carried::moved(self.project, version, self.sealed.of(version)?, &attribute_declarations(&self.attrs)?).map_err(shown)
    }

    /// The act in which the wall carries `carried`.
    pub(crate) fn carries(&self, carried: &Carried) -> Result<Command, String> {
        carry(&self.world, carried)
    }

    /// The act in which the wall states `facts` as a version to move to, as an outside caller states them.
    pub(crate) fn carries_facts(&self, facts: Vec<ActFact>) -> Result<Command, String> {
        carry_facts(&self.world, facts)
    }

    /// The act in which the project wall states `facts` as a version it declares, as an outside caller states them.
    pub(crate) fn project_carries_facts(&self, facts: Vec<ActFact>) -> Result<Command, String> {
        carry_facts(&self.project_world, facts)
    }

    /// The act in which the project wall carries `carried`.
    pub(crate) fn project_carries(&self, carried: &Carried) -> Result<Command, String> {
        carry(&self.project_world, carried)
    }

    /// The project declares `version`.
    pub(crate) async fn declare<B: Body>(&self, version: &Version<B>) -> Result<(), String> {
        self.sealed.declared(&self.walls, &self.project_writer, self.project_carries(&self.declared(version)?)?, version, "the project declares a kind version").await
    }

    /// The act in which the wall moves to version `number` of the node kind (counted from 1).
    pub(crate) fn moving(&self, number: usize) -> Result<Command, String> {
        let target = number.checked_sub(1).and_then(|place| self.versions.get(place)).ok_or_else(|| format!("no version {number} of the node kind"))?;
        carry(&self.world, &self.moved(target)?)
    }

    /// A member in `state` with `weight`, not yet started.
    pub(crate) fn member(&self, state: &str, weight: i64) -> Result<Starting, String> {
        let pinned = Shelf::<Entity>::of(self.project).declared(MEMBER, member_kind(&self.attrs)?).map_err(shown)?.1;
        Ok(Starting::of_version(&pinned).map_err(shown)?
            .stating(FactAsk::new(self.attrs.state, text(state)?, Stance::Assert))
            .stating(FactAsk::new(self.attrs.weight, FactValue::number(weight), Stance::Assert)))
    }

    /// The act that starts `member`.
    pub(crate) fn starts(&self, member: &Starting) -> Result<Command, String> {
        self.world.starts(member)
    }

    /// A member started in `state`, applied.
    pub(crate) async fn started(&self, state: &str, weight: i64) -> Result<Starting, String> {
        let member = self.member("a", weight)?;
        self.applies(self.starts(&member)?, "a member is started in its first state").await?;
        if state != "a" {
            self.applies(self.moves_member(&member, state)?, "a member moves to its state").await?;
        }
        Ok(member)
    }

    /// The act that begins a node of version `version` of the node kind in `state`, `first` and `others` its members, stating the
    /// `limit` and the `label` when given. Its node is returned beside it.
    pub(crate) fn begins(
        &self,
        version: i64,
        state: &str,
        members: &[&Starting],
        limit: Option<i64>,
        label: Option<&str>,
    ) -> Result<(Command, Beginning), String> {
        let command = self.world.command("begins a node", Vec::new())?;
        let (first, others) = members.split_first().ok_or_else(|| String::from("a node is begun by its first member"))?;
        let mut node = Beginning::by(self.writer.wall(), command.transaction(), 0, *first, Under::of(GROUP, version).map_err(shown)?).map_err(shown)?;
        for other in others {
            node = node.with(*other);
        }
        node = node.stating(Ask::Fact { attribute: self.attrs.state, value: text(state)? });
        if let Some(held) = limit {
            node = node.stating(Ask::Fact { attribute: self.attrs.limit, value: FactValue::number(held) });
        }
        if let Some(held) = label {
            node = node.stating(Ask::Fact { attribute: self.attrs.label, value: text(held)? });
        }
        Ok((command.beginning(node.clone()), node))
    }

    /// The act in which `member` joins `node`.
    pub(crate) fn joins(&self, member: &Starting, node: &Beginning) -> Result<Command, String> {
        Ok(self.world.command("joins a node", Vec::new())?.joining(member, node))
    }

    /// The act in which `member` leaves `node`.
    pub(crate) fn leaves(&self, member: &Starting, node: &Beginning) -> Result<Command, String> {
        Ok(self.world.command("leaves a node", Vec::new())?.leaving(member, node))
    }

    /// The act that states `state` of `node`.
    pub(crate) fn moves_node(&self, node: &Beginning, state: &str) -> Result<Command, String> {
        self.states(node, self.attrs.state, text(state)?, Stance::Assert)
    }

    /// The act that states or takes back the fact of `attribute` of `node`.
    pub(crate) fn states(&self, node: &Beginning, attribute: Uuid, value: FactValue, stance: Stance) -> Result<Command, String> {
        Ok(self.world.command("states a fact of a node", Vec::new())?.changing(Changing::node(node.id()).stating(FactAsk::new(attribute, value, stance))))
    }

    /// The act that moves `member` to `state`.
    pub(crate) fn moves_member(&self, member: &Starting, state: &str) -> Result<Command, String> {
        Ok(self.world.command("moves a member", Vec::new())?.changing(Changing::new(member.unit()).stating(FactAsk::new(self.attrs.state, text(state)?, Stance::Assert))))
    }

    /// The act that states the weight of `member`.
    pub(crate) fn weighs(&self, member: &Starting, weight: i64) -> Result<Command, String> {
        Ok(self.world.command("weighs a member", Vec::new())?.changing(Changing::new(member.unit()).stating(FactAsk::new(self.attrs.weight, FactValue::number(weight), Stance::Assert))))
    }

    /// The outcome of `command` on this wall.
    pub(crate) async fn apply(&self, command: Command) -> Result<Outcome, Refusal> {
        let got = self.writer.apply(command.clone()).await;
        if let (Ok(outcome), Ok(mut held)) = (&got, self.log.lock()) {
            held.push((command, outcome.clone()));
        }
        got
    }

    /// `command` must be applied.
    pub(crate) async fn applies(&self, command: Command, what: &str) -> Result<(), String> {
        ok(self.apply(command).await, what)
    }

    /// `command` must be refused with `rule`.
    pub(crate) async fn refuses(&self, command: Command, rule: Rule, what: &str) -> Result<(), String> {
        denied(self.apply(command).await, Cause::Kind(rule), what)
    }
}
