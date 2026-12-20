//! One wall's origin, the ids its triggers name, and the founding act of the wall.

use crate::outcome::shown;
use base::id::{self, Uuid};
use engine::command::{Command, Declare, DeclaringCommand, Founding, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::kind_rules::carried::Carried;
use engine::outcome::Outcome;
use record::path::Move;
use record::value::{Permit, Sides};
use base::id as attribute;
use base::id as measure;
use std::sync::Arc;
use trigger::claim::{Named, Signer};
use trigger::key::{KeyNamed, OriginKey};
use unit::records::Stateful;

/// The name of the generic kind of the first agent of every wall.
pub const AGENT: &str = "Agent";

/// The attribute the agent kind states its state by when a world states it apart from its own attribute (`AgentState::Apart`).
pub const AGENT_STATE: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0a02);

/// The unit class the first agent's kind is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentClass {
    /// The generic `Agent` class of the unit crate (design.md section 4, generic unit kinds).
    Generic,
    /// The entity class, standing in for the generic class under the name "Agent".
    Entity,
}

/// The attribute the agent kind states its state by, and so which declaration the founding act carries and which the world's first
/// command does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentState {
    /// The world's own attribute: the founding act declares it, and the first command declares the measure only.
    World,
    /// `AGENT_STATE`, which no check states: the founding act declares it, and the first command declares the world's attribute
    /// and the measure.
    Apart,
    /// `AGENT_STATE`, and the agent kind describes the world's attribute beside it: the founding act declares both, and the first
    /// command declares the measure only.
    Described,
}

/// What a wall's founding act states about its automation agent (founder-rulings.md#atoms-and-units, "the wall's automation agent, granted at
/// founding"): none, or the grants it gives it (no default set: the founding states each one, and `Granting(vec![])` states none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Automated {
    /// The founding starts no automation agent.
    Absent,
    /// The founding starts the automation agent under the agent kind and grants it these operations.
    Granting(Vec<action::operation::Operation>),
}

/// What a test declared after the founding and then named in its units' kinds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Grown {
    Attribute(Uuid),
    Measure(Uuid),
}

/// One wall's origin and the ids its triggers name.
#[derive(Debug, Clone)]
pub struct World {
    pub wall: Uuid,
    pub origin: Uuid,
    pub key: Uuid,
    pub secret: Vec<u8>,
    pub agent: Uuid,
    pub action: Uuid,
    pub measure: Uuid,
    pub attribute: Uuid,
    /// The measures the world's first command declares beside its own: none unless a test's units hold value in more than one.
    pub also_measured: Vec<Uuid>,
    /// The attributes beside its own the world's units state, which its tests declare by acts of their own: none unless a test's
    /// units state more.
    pub also_stated: Vec<Uuid>,
    /// The attributes the founding act declares beside the agent kind's state, each with its limits: a project wall founds with
    /// every attribute the kinds it carries name, so the declaration door (JG056) admits each, and no act after the founding
    /// declares them. Empty when the founding act declares the agent kind's state only.
    pub founded_with: Vec<FactDeclaration>,
    /// The attributes beside its own that the agent kind describes, each not sensitive, which the founding act declares with the
    /// limits given (`describing`): none unless a test's units state more.
    pub described: Vec<(Uuid, StatedLimits)>,
    /// The attributes the nodes of a test state beside their state: the node kind describes them, each not sensitive, and the founding
    /// act declares each but the world's own attribute with the limits given (`approving`, `stating_on_nodes`).
    pub node_described: Vec<(Uuid, StatedLimits)>,
    /// The yes or no attribute the nodes of a scene and its replay state their approval under (`approving`).
    pub approval: Uuid,
    /// The name of the kind the treasury is started under, at version 1: the kind of a unit that owes and holds unless the world says
    /// another (`treasured_by`).
    pub treasury_kind: Option<&'static str>,
    /// Whether the wall moves to kinds its own project declares on demand (`Mounted`), and its treasury is a unit of such a kind: the
    /// project is founded first with the world's attributes and measures and declares its measures (`crate::mounted::mount`).
    pub mounts: bool,
    /// The project's wall, which declares each kind version before the wall moves to it, once the world is founded with `mounts`.
    pub mounted: Option<Arc<crate::mounted::Mounted>>,
    /// Whether the wall moves to the node kind when it boots (`with_nodes`): only a test that begins a node needs it.
    pub nodes: bool,
    /// The attributes and measures a test declared after the founding and then named in its units' kinds, in the order it did: the
    /// kinds of a unit that holds value stand at the version one more than their number, each version naming those declared before it
    /// (a kind names only attributes and measures a declaration stands for, JG056, so a kind moves after the declaration, never before).
    pub grown: Arc<std::sync::Mutex<Vec<Grown>>>,
    /// The attributes of `grown` whose declaration stands no more (ended): the version the wall moves to next no longer names them.
    pub ended: Arc<std::sync::Mutex<Vec<Uuid>>>,
    /// The declarations of the attributes of `grown`, as the test made them: they stand for what a kind names beside the founding's.
    pub grown_facts: Arc<std::sync::Mutex<Vec<FactDeclaration>>>,
    /// The limits the founding act declares the agent kind's state by: any text unless a test states them (`limited`).
    pub state_limits: StatedLimits,
    /// The attributes the carried agent kind's covers name beside the founding act's declarations, which an act after the founding
    /// declares: the covers stand for every attribute the wall's kinds name (JG056), and the founding declares only the state.
    pub covered: Vec<Uuid>,
    /// What the founding act states about the wall's automation agent.
    pub automated: Automated,
    /// The automation agent the founding act starts under the agent kind, made with the first agent when the world is automated.
    pub automation: Option<Starting>,
    /// The operations the founding act does not grant the first agent: none unless a test withholds some.
    pub withheld: Vec<action::operation::Operation>,
    /// The operations the founding act grants the first agent within a scope, each with its scope, beside its open grants: none
    /// unless a test limits some.
    pub within: Vec<(action::operation::Operation, engine::grant::Clauses)>,
    /// The class of the first agent's kind.
    pub class: AgentClass,
    /// The attribute the first agent's kind states its state by.
    pub state: AgentState,
    /// The first agent of the wall: the unit its founding act starts under the agent kind (every unit has a kind, the founding act
    /// is no exception). Made once the wall's id is known, because its pins are the wall's.
    pub first_agent: Option<Starting>,
    /// The unit every value of the tests comes from, when the tests move value: it may owe and hold, and is started by
    /// `opens_treasury`, one command, so that a path gives a unit value in a command of its own (design.md 4.2: a command holds one
    /// primitive). Made by the folder once the wall is known, because its kind is the wall's.
    pub treasury: Option<Starting>,
    /// The project that declares the first agent's kind.
    pub project: Uuid,
    /// Whether this world's wall is the project: its founding act declares the agent kind (design.md 4.7), and its wall's id is the
    /// project's.
    pub projecting: bool,
    /// The project's act that declared the agent kind, sealed, which the founding act of every wall but the project carries as it
    /// moves to the kind (`support::declared_by`).
    pub declaring: Option<engine::kind_rules::declaring::Declaring>,
    /// The founding act of the wall it was made for, kept so that a replay of the wall founds it with the same act.
    pub founding: Arc<std::sync::Mutex<Option<(Uuid, Command)>>>,
    /// What came of the founding act of the world's wall.
    pub founded: Arc<std::sync::Mutex<Option<Outcome>>>,
}

impl World {
    /// A world whose first agent is of the generic `Agent` class and states its state by the world's attribute.
    #[must_use]
    pub fn generic() -> Self {
        Self::of(AgentClass::Generic, AgentState::World)
    }

    /// A world whose first agent is of the entity class, standing in for the generic class, stating by the world's attribute.
    #[must_use]
    pub fn entity_agent() -> Self {
        Self::of(AgentClass::Entity, AgentState::World)
    }

    /// A world whose first agent is of the generic class and states its state by `AGENT_STATE`, an attribute no check states.
    #[must_use]
    pub fn state_apart() -> Self {
        Self::of(AgentClass::Generic, AgentState::Apart)
    }

    /// A world whose first agent is of the generic class, states its state by `AGENT_STATE` and describes the world's attribute.
    #[must_use]
    pub fn describing() -> Self {
        Self::of(AgentClass::Generic, AgentState::Described)
    }

    /// A world whose first agent is of the generic class, states its state by `AGENT_STATE` and describes the world's attribute, and
    /// whose wall moves to kinds its own project declares on demand, its treasury a unit of such a kind (`mounts`).
    #[must_use]
    pub fn mounting() -> Self {
        let mut world = Self::of(AgentClass::Generic, AgentState::Described);
        world.mounts = true;
        world
    }

    /// The world whose wall moves to the node kind when it boots.
    #[must_use]
    pub const fn with_nodes(mut self) -> Self {
        self.nodes = true;
        self
    }

    /// The world whose agent state is stated under its own attribute, so that the wall declares no attribute beside its own.
    #[must_use]
    pub const fn stating_state_by_its_attribute(mut self) -> Self {
        self.state = AgentState::World;
        self
    }

    /// The world whose units' kinds also declare the measure `held`, which its first command declares.
    #[must_use]
    pub fn also_measuring(mut self, held: Uuid) -> Self {
        self.also_measured.push(held);
        self
    }

    /// A key of this origin and this key id with another secret: a signature made with it is not the origin's.
    pub fn forged_key(&self) -> Result<OriginKey, String> {
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, &Self::fresh_secret()).map_err(shown)
    }

    /// The world whose agent kind also describes each of `attributes`, not sensitive, the ones its units state beside the world's own;
    /// the founding act declares each with the limits given.
    #[must_use]
    pub fn describes(mut self, attributes: Vec<(Uuid, StatedLimits)>) -> Self {
        self.described = attributes;
        self
    }

    /// The world whose node kind describes its approval attribute, a yes or no, the one the nodes of a scene and its replay state.
    #[must_use]
    pub fn approving(mut self) -> Self {
        self.node_described = vec![(self.approval, StatedLimits::yes_no(0, 1))];
        self
    }

    /// The world whose node kind describes the world's own attribute, the one its nodes state as a ward.
    #[must_use]
    pub fn stating_on_nodes(mut self) -> Self {
        self.node_described.push((self.attribute, Self::any_text()));
        self
    }

    /// The world whose treasury is a unit of the kind `name`, which the wall holds before its treasury is started: a world whose units
    /// hold value in a kind that declares its measures moves value from a treasury of such a kind (design.md, section 5).
    #[must_use]
    pub const fn treasured_by(mut self, name: &'static str) -> Self {
        self.treasury_kind = Some(name);
        self
    }

    /// 64 fresh bytes, of which a key takes its secret.
    fn fresh_secret() -> Vec<u8> {
        id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
    }

    /// This world as its own project: its founding act declares the agent kind (design.md 4.7), and its wall's id is the project's.
    #[must_use]
    pub fn projected(mut self) -> Self {
        self.projecting = true;
        self
    }

    /// The project this world's wall is founded under (design.md 4.7, 8: an org is the dev wall, a project is a product wall, and every
    /// consumer under a product holds the product's version): a world of its own wall that declares the agent kind this world's wall moves
    /// to. The kind is read from the attributes it names, so the project takes every one this world states it by, the world's own, the
    /// ones it describes and its nodes describe, and the limits it states its state by; `Carried::traced` then finds the version the
    /// wall carries the one the project declared. The one place a wall's project is made, so no scene founds the two by different
    /// attributes.
    #[must_use]
    pub fn project_world(&self) -> Self {
        let mut project = Self::of(self.class.clone(), self.state.clone());
        project.projecting = true;
        project.attribute = self.attribute;
        project.measure = self.measure;
        project.approval = self.approval;
        project.state_limits = self.state_limits.clone();
        project.also_measured.clone_from(&self.also_measured);
        project.also_stated.clone_from(&self.also_stated);
        project.described.clone_from(&self.described);
        project.node_described.clone_from(&self.node_described);
        project
    }

    /// This world with one attribute more that its units state beside its own, which its tests declare by acts of their own.
    #[must_use]
    pub fn stating_more(mut self) -> Self {
        self.also_stated.push(attribute::issue());
        self
    }

    /// This world, whose founding act declares the agent kind's state by `limits`.
    #[must_use]
    pub fn limited(mut self, limits: StatedLimits) -> Self {
        self.state_limits = limits;
        self
    }

    /// This world, whose carried agent kind's covers name `covered` beside the founding act's declarations.
    #[must_use]
    pub fn covering(mut self, covered: Vec<Uuid>) -> Self {
        self.covered = covered;
        self
    }

    /// This world, whose founding act states `automated` for the automation agent.
    #[must_use]
    pub fn automated(mut self, automated: Automated) -> Self {
        self.automated = automated;
        self
    }

    /// The limits of a text of at most 64 characters, of letters, digits, spaces and punctuation: the state of an automated wall.
    #[must_use]
    pub fn words() -> StatedLimits {
        StatedLimits::text(0, 64, engine::declaration::format::every())
    }

    /// The wall's automation agent: the unit its founding act starts beside the first agent.
    pub fn automation(&self) -> Result<Uuid, String> {
        self.automation.as_ref().map(Starting::unit).ok_or_else(|| String::from("the automation agent is made when the wall is known"))
    }

    /// The start of the wall's automation agent, as the founding act started it.
    pub fn automation_unit(&self) -> Result<Starting, String> {
        self.automation.clone().ok_or_else(|| String::from("the automation agent is made when the wall is known"))
    }

    /// This world with one measure more, which its first command declares beside its own.
    #[must_use]
    pub fn measuring_more(mut self) -> Self {
        self.also_measured.push(measure::issue());
        self
    }

    /// A world with the class and state given.
    #[must_use]
    pub fn of(class: AgentClass, state: AgentState) -> Self {
        Self {
            wall: id::issue(),
            origin: id::issue(),
            key: id::issue(),
            secret: Self::fresh_secret(),
            agent: id::issue(),
            first_agent: None,
            treasury: None,
            project: id::issue(),
            projecting: false,
            declaring: None,
            action: id::issue(),
            measure: measure::issue(),
            attribute: attribute::issue(),
            also_measured: Vec::new(),
            also_stated: Vec::new(),
            founded_with: Vec::new(),
            described: Vec::new(),
            node_described: Vec::new(),
            approval: attribute::issue(),
            treasury_kind: None,
            mounts: false,
            mounted: None,
            nodes: false,
            grown: Arc::new(std::sync::Mutex::new(Vec::new())),
            ended: Arc::new(std::sync::Mutex::new(Vec::new())),
            grown_facts: Arc::new(std::sync::Mutex::new(Vec::new())),
            state_limits: Self::any_text(),
            covered: Vec::new(),
            automated: Automated::Absent,
            automation: None,
            withheld: Vec::new(),
            within: Vec::new(),
            class,
            state,
            founding: Arc::new(std::sync::Mutex::new(None)),
            founded: Arc::new(std::sync::Mutex::new(None)),
        }
    }

    /// The attribute the first agent's kind states its state by.
    #[must_use]
    pub const fn state_attribute(&self) -> Uuid {
        match self.state {
            AgentState::World => self.attribute,
            AgentState::Apart | AgentState::Described => AGENT_STATE,
        }
    }

    /// The kind of the first agent, of the generic `Agent` class, starting as `active`.
    pub fn agent_kind(&self) -> Result<unit::shelf::Version<unit::agent::Agent>, String> {
        let mut body = unit::agent::Agent::new(self.state_attribute(), "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?;
        if self.state == AgentState::Described {
            body = body.with(self.attribute, unit::records::Sensitivity::NotSensitive).map_err(shown)?;
        }
        for (each, _limits) in &self.described {
            body = body.with(*each, unit::records::Sensitivity::NotSensitive).map_err(shown)?;
        }
        Ok(unit::shelf::Shelf::<unit::agent::Agent>::of(self.project).declared(AGENT, body).map_err(shown)?.1)
    }

    /// The kind of the first agent, of the entity class named "Agent", starting as `active`.
    pub fn entity_kind(&self) -> Result<unit::shelf::Version<unit::records::Entity>, String> {
        let mut body = unit::records::Entity::new(self.state_attribute(), "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?;
        if self.state == AgentState::Described {
            body = body.with(self.attribute, unit::records::Sensitivity::NotSensitive).map_err(shown)?;
        }
        for (each, _limits) in &self.described {
            body = body.with(*each, unit::records::Sensitivity::NotSensitive).map_err(shown)?;
        }
        Ok(unit::shelf::Shelf::<unit::records::Entity>::of(self.project).declared(AGENT, body).map_err(shown)?.1)
    }

    /// The kind of the first agent as the founding act carries it, of this world's class, with `covers`, the declarations that stand
    /// for its attributes: the project declares it, every other wall moves to it carrying the project's act (design.md 4.7).
    fn carried<'a>(&self, covers: impl IntoIterator<Item = &'a FactDeclaration>) -> Result<Carried, String> {
        match (&self.declaring, self.projecting, self.class.clone()) {
            (None, true, AgentClass::Generic) => Carried::declared(self.project, &self.agent_kind()?, covers).map_err(shown),
            (None, true, AgentClass::Entity) => Carried::declared(self.project, &self.entity_kind()?, covers).map_err(shown),
            (Some(declaring), false, AgentClass::Generic) => Carried::moved(self.project, &self.agent_kind()?, declaring.clone(), covers).map_err(shown),
            (Some(declaring), false, AgentClass::Entity) => Carried::moved(self.project, &self.entity_kind()?, declaring.clone(), covers).map_err(shown),
            (Some(_), true, _) | (None, false, _) => Err(String::from("a wall founds as a project with no declaring act, or as another wall with the project's")),
        }
    }

    /// The start of a unit of the first agent's kind, which gives it its kind, its version and its two sides: the engine issued its
    /// unit's id.
    pub fn agent_start(&self) -> Result<Starting, String> {
        match self.class {
            AgentClass::Generic => Starting::of_version(&self.agent_kind()?),
            AgentClass::Entity => Starting::of_version(&self.entity_kind()?),
        }
        .map_err(shown)
    }

    /// The declarations the founding act makes, in order: the agent kind's state, the world's attribute when the kind describes it,
    /// every attribute it describes, every attribute but the world's own the node kind describes, and every attribute of `founded_with`.
    pub fn founded_declarations(&self) -> Result<Vec<FactDeclaration>, String> {
        let mut declared = vec![FactDeclaration::parse(&self.state_attribute().to_string(), &self.state_limits).map_err(shown)?];
        if self.state == AgentState::Described {
            declared.push(FactDeclaration::parse(&self.attribute.to_string(), &Self::any_text()).map_err(shown)?);
        }
        for (each, limits) in self.described.iter().chain(self.node_described.iter().filter(|(each, _)| *each != self.attribute)) {
            declared.push(FactDeclaration::parse(&each.to_string(), limits).map_err(shown)?);
        }
        declared.extend(self.founded_with.iter().cloned());
        Ok(declared)
    }

    /// The agent kind version as the project declares it or as a wall moves to it, held to the declarations the founding act makes.
    pub fn kind_carried(&self) -> Result<Carried, String> {
        self.carried(&self.covers()?)
    }

    /// The declarations that stand for what the agent kind and the wall's kinds name: the founding act's, and one for each attribute
    /// of `covered`, a text of the state's limits.
    pub fn covers(&self) -> Result<Vec<FactDeclaration>, String> {
        let mut covers = self.founded_declarations()?;
        for attribute in &self.covered {
            covers.push(FactDeclaration::parse(&attribute.to_string(), &self.state_limits).map_err(shown)?);
        }
        covers.extend(self.grown_facts.lock().map_err(shown)?.iter().cloned());
        Ok(covers)
    }

    /// `founding`, declaring each attribute the founding act declares (JG056), the wall declaring nothing before it.
    pub fn declared_at(&self, founding: Founding) -> Result<Founding, String> {
        Ok(self.founded_declarations()?.into_iter().fold(founding, Founding::declaring))
    }

    /// Make the first agent for the wall `wall`: its start is pinned to the agent kind, and the world's agent is the unit it starts.
    pub fn first_agent_of(&mut self) -> Result<(), String> {
        let first = self.agent_start()?;
        self.agent = first.unit();
        self.first_agent = Some(first);
        if let Automated::Granting(_) = self.automated {
            self.automation = Some(self.agent_start()?);
        }
        if self.mounts {
            self.treasury = Some(self.treasury_start()?);
        }
        Ok(())
    }

    /// The start of the treasury of a world that `mounts`: a unit of the treasury kind that owes and holds, active, stating the world's
    /// attribute and every attribute the world describes whose declaration is required (JG314: a start missing a required fact is
    /// refused), with a value that declaration checks.
    fn treasury_start(&self) -> Result<Starting, String> {
        let value = base::fact::FactValue::text(base::text::parse("a treasury").map_err(shown)?).map_err(shown)?;
        let begun = match self.treasury_kind {
            Some(name) => Starting::of_version(&unit::shelf::Shelf::<unit::records::Entity>::of(self.project).declared(name, self.valued_kind(Self::sides(true, true))?).map_err(shown)?.1).map_err(shown),
            None => self.valued_start(Self::sides(true, true)),
        }?;
        let mut treasury = begun.stating(self.active()?);
        // A world that states its state by its attribute has the one fact, the state: a second value under it would be a state no kind
        // names, and the treasury would block every move of its kind.
        if self.state_attribute() != self.attribute {
            treasury = treasury.stating(engine::command::FactAsk::new(self.attribute, value.clone(), record::fact::Stance::Assert));
        }
        for (each, limits) in &self.described {
            let declaration = FactDeclaration::parse(&each.to_string(), limits).map_err(shown)?;
            if declaration.need() == base::fact::Need::Required {
                let checked = declaration.check(&value).map_err(shown)?;
                treasury = treasury.stating(engine::command::FactAsk::new(checked.attribute(), checked.value().clone(), record::fact::Stance::Assert));
            }
        }
        Ok(treasury)
    }

    /// The Entity kind of a unit that starts in the state "active" with the world's attribute and every one it describes, may hold value
    /// in the world's measure and each it also measures, and has the two sides given, as the founding names it.
    pub fn valued_kind(&self, sides: Sides) -> Result<unit::records::Entity, String> {
        self.valued_kind_of(sides, &[])
    }

    /// As `valued_kind`, naming also the first `grown` attributes and measures a test declared since, but the ones whose declaration
    /// ended.
    pub fn valued_kind_of(&self, sides: Sides, grown: &[Grown]) -> Result<unit::records::Entity, String> {
        let ended = self.ended.lock().map_err(shown)?.clone();
        let mut entity = unit::records::Entity::new(self.state_attribute(), "active", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?;
        if self.state_attribute() != self.attribute {
            entity = entity.with(self.attribute, unit::records::Sensitivity::NotSensitive).map_err(shown)?;
        }
        for (each, _limits) in &self.described {
            entity = entity.with(*each, unit::records::Sensitivity::NotSensitive).map_err(shown)?;
        }
        for each in grown {
            if let Grown::Attribute(attribute) = each
                && !ended.contains(attribute)
            {
                entity = entity.with(*attribute, unit::records::Sensitivity::NotSensitive).map_err(shown)?;
            }
        }
        let mut valued = entity.valued(sides).measuring(self.measure).map_err(shown)?;
        for held in &self.also_measured {
            valued = valued.measuring(*held).map_err(shown)?;
        }
        for each in grown {
            if let Grown::Measure(held) = each {
                valued = valued.measuring(*held).map_err(shown)?;
            }
        }
        Ok(valued)
    }

    /// The versions a wall of this world holds of the kind of a unit with `sides`: the chain, one version for the founding and one for
    /// each attribute or measure a test named since.
    pub fn valued_chain(&self, sides: Sides) -> Result<Vec<unit::shelf::Version<unit::records::Entity>>, String> {
        let grown = self.grown.lock().map_err(shown)?.clone();
        let mut shelf = unit::shelf::Shelf::<unit::records::Entity>::of(self.project);
        let mut chain = Vec::new();
        for named in 0..=grown.len() {
            let named_so_far = grown.get(..named).ok_or_else(|| String::from("a chain version names no more attributes than were declared"))?;
            let (next, version) = shelf.declared(Self::valued_name(sides.clone()), self.valued_kind_of(sides.clone(), named_so_far)?).map_err(shown)?;
            shelf = next;
            chain.push(version);
        }
        Ok(chain)
    }

    /// A start of a unit of the kind of `sides`: its kind, version and sides come from the kind version, and it states no fact yet.
    pub fn valued_start(&self, sides: Sides) -> Result<Starting, String> {
        Starting::of_version(&self.valued_version(sides)?).map_err(shown)
    }

    /// The name of the kind of a unit with the sides given, which the wall moves to when it boots: one kind to a pair of sides.
    #[must_use]
    pub const fn valued_name(sides: Sides) -> &'static str {
        match (sides.owe(), sides.hold()) {
            (Permit::Allowed, Permit::Allowed) => "till",
            (Permit::Refused, Permit::Allowed) => "purse",
            (Permit::Allowed, Permit::Refused) => "debtor",
            (Permit::Refused, Permit::Refused) => "plain",
        }
    }

    /// The version a wall of this world holds of the kind of a unit with `sides`: its measure and its two sides come from the kind, and a
    /// start of it is made from this version (`Starting::of_version`).
    pub fn valued_version(&self, sides: Sides) -> Result<unit::shelf::Version<unit::records::Entity>, String> {
        self.valued_chain(sides)?.pop().ok_or_else(|| String::from("the chain of versions is never empty"))
    }

    /// The version of the node kind every node of the attack and bars tests is begun under: "open", holding members that are "open"
    /// nodes or "active" units, with no rule on counts; it describes its state and the attributes the nodes state, and no other.
    pub fn open_node_kind(&self) -> Result<unit::shelf::Version<unit::membership::Membership>, String> {
        let mut stating = unit::membership::Membership::stating(self.state_attribute(), unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["open", "active"], unit::membership::Direction::Flat)
            .and_then(|stating| stating.rule("open", "open", unit::membership::Count::any(), unit::membership::Count::any()))
            .and_then(|stating| stating.rule("open", "active", unit::membership::Count::any(), unit::membership::Count::any()))
            .map_err(shown)?;
        for (each, _) in &self.node_described {
            stating = stating.fact(*each, unit::records::Sensitivity::NotSensitive).map_err(shown)?;
        }
        let body = stating.declared().map_err(shown)?;
        Ok(unit::shelf::Shelf::<unit::membership::Membership>::of(self.project).declared(crate::shared::NODE, body).map_err(shown)?.1)
    }

    /// The start of a unit of the kind of a unit with `sides`, in its state and stating one fact; the engine issued its unit's id.
    pub fn valued_starting(&self, sides: Sides) -> Result<Starting, String> {
        Ok(self.valued_start(sides)?.stating(self.active()?).stating(self.fact("a name")?))
    }

    /// `minor` as an amount.
    pub fn amount(minor: i64) -> Result<i64, String> {
        base::amount::parse_minor(minor).map_err(shown)
    }

    /// The command that starts a unit of the kind of a unit with `sides`, and the id the engine issued to the unit. It holds no value:
    /// value comes by a path, in a command of its own (`Mounting::change`).
    pub fn start(&self, sides: Sides) -> Result<(Command, Uuid), String> {
        let starting = self.valued_starting(sides)?;
        let unit = starting.unit();
        Ok((self.starts(&starting)?, unit))
    }

    /// The founding act of the wall: it starts the first agent under the agent kind, carries that kind's version, declares the
    /// agent kind's state and every attribute of `founded_with`, and grants the agent every operation the tests call (design.md
    /// 4.5: every wall is first founded, and no act is exempt).
    pub fn founds(&self) -> Result<Command, String> {
        let first = self.first_agent.clone().ok_or_else(|| String::from("the first agent is made when the wall is known"))?;
        let founding = Founding::new(self.received()?, String::from("founds the wall"), first, &self.kind_carried()?).map_err(shown)?;
        let mut founding = self.declared_at(founding)?;
        for operation in engine::grant::operations().filter(|operation| !self.withheld.contains(operation)) {
            founding = founding.granting(operation);
        }
        for (operation, scope) in &self.within {
            founding = founding.granting_within(operation.clone(), scope.clone());
        }
        match &self.automated {
            Automated::Absent => Command::try_from(founding).map_err(shown),
            Automated::Granting(operations) => {
                let mut automation = engine::command::Automation::new(self.automation_unit()?);
                for operation in operations {
                    automation = automation.granting(operation.clone());
                }
                Command::try_from(founding.automated_by(automation)).map_err(shown)
            }
        }
    }

    /// The declarations that stand for the world's attribute after its founding: its one text declaration.
    pub fn standing_declarations(&self) -> Result<Vec<FactDeclaration>, String> {
        Ok(vec![FactDeclaration::parse(&self.attribute.to_string(), &Self::any_text()).map_err(shown)?])
    }

    /// The founding act of this world's wall, made once for the wall: the same act every time it is asked for, so that a replay
    /// of the wall founds it with the act the first run did.
    pub fn founding(&self) -> Result<Command, String> {
        let mut held = self.founding.lock().map_err(shown)?;
        if let Some((wall, command)) = held.as_ref()
            && *wall == self.wall
        {
            return Ok(command.clone());
        }
        let command = self.founds()?;
        *held = Some((self.wall, command.clone()));
        Ok(command)
    }

    /// What came of the founding act of this world's wall: the outcome `Lane::found` was given.
    pub fn founded(&self) -> Result<Outcome, String> {
        self.founded.lock().map_err(shown)?.clone().ok_or_else(|| String::from("the world's wall was not founded"))
    }

    /// The first command of a wall: it declares this world's measure and each it also measures, and, when the agent kind states its
    /// state apart, this world's attribute, a text, and does nothing else (JG064): an attribute and a measure are no unit
    /// (founder-rulings.md#fact-and-unit), so no unit is started for them.
    pub fn bootstrap(&self) -> Result<DeclaringCommand, String> {
        let held = measure::parse(&self.measure.to_string()).map_err(shown)?;
        let mut first = self.declaring("declares what the units of the tests state and hold")?;
        if self.state == AgentState::Apart {
            first = first.declaring(Declare::Fact(FactDeclaration::parse(&self.attribute.to_string(), &Self::any_text()).map_err(shown)?));
        }
        first = first.declaring(Declare::Measure(held));
        for also in &self.also_measured {
            first = first.declaring(Declare::Measure(measure::parse(&also.to_string()).map_err(shown)?));
        }
        Ok(first)
    }

    /// The limits of a text the tests state: any length up to the most a text holds, of letters, digits, spaces and
    /// punctuation (type 4, classes 1 + 2 + 4 + 8).
    #[must_use]
    pub fn any_text() -> StatedLimits {
        StatedLimits::text(0, 1_048_576, engine::declaration::format::every())
    }

    /// A command that declares and ends and does nothing else (JG064, held by the compiler): its reason only.
    pub fn declaring(&self, reason: &str) -> Result<DeclaringCommand, String> {
        DeclaringCommand::new(self.received()?, String::from(reason)).map_err(shown)
    }

    /// The origin's private key: it stays with the origin, the engine is given its public key only (`Lane::found`).
    pub fn origin_key(&self) -> Result<OriginKey, String> {
        OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key, KeyNamed::Agent => self.agent }, &self.secret).map_err(shown)
    }

    /// The origin's signer under `key`, with a custom key of its own: a value-moving ask carries one (founder-rulings.md#transaction,
    /// answer 4). It signs the hash of the command it is given when the command is sent (design.md E1).
    pub fn received_with(&self, key: OriginKey) -> Result<Signer, String> {
        let id = id::issue();
        let custom = format!("key-{id}");
        self.claimed(key, id, Some(custom.as_str()))
    }

    /// The signer of `key` with the trigger's id and the custom key given.
    pub fn claimed(&self, key: OriginKey, id: Uuid, custom: Option<&str>) -> Result<Signer, String> {
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => id,
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        Signer::new(key, named, trigger::claim::Custom::stored(custom)).map_err(shown)
    }

    /// The origin's own signer.
    pub fn received(&self) -> Result<Signer, String> {
        self.received_with(self.origin_key()?)
    }

    /// `command` as a front delivers it: the origin's own signer signs its hash naming the action of the operations it calls, or,
    /// for a command that calls none (JG419, `Command::signed`), the world's action, which the writer refuses for what it calls.
    pub fn delivered(&self, command: Command) -> Result<Command, String> {
        let received = match command.signed() {
            Ok(received) => received,
            Err(trigger::refusal::Refusal::ActionNotOperation) => {
                self.received()?.sign(command.hash().map_err(shown)?, self.action).map_err(shown)?
            }
            Err(refusal) => return Err(format!("the command's trigger refused it: {refusal:?}")),
        };
        Ok(command.delivered(received))
    }

    /// A command with no record row: the transaction's own reason and paths only.
    pub fn command(&self, reason: &str, moves: Vec<Move>) -> Result<Command, String> {
        let reason = String::from(reason);
        Command::new(self.received()?, reason, moves).map_err(shown)
    }

    /// The two sides of a record unit: whether it may owe and whether it may hold.
    #[must_use]
    pub const fn sides(owe: bool, hold: bool) -> Sides {
        Sides::declare(if owe { Permit::Allowed } else { Permit::Refused }, if hold { Permit::Allowed } else { Permit::Refused })
    }

    /// The fact a unit states: `name`, a text, of the world's attribute.
    pub fn fact(&self, name: &str) -> Result<engine::command::FactAsk, String> {
        let name = base::text::parse(name).map_err(shown)?;
        Ok(engine::command::FactAsk::new(self.attribute, base::fact::FactValue::text(name).map_err(shown)?, record::fact::Stance::Assert))
    }

    /// The fact that puts a unit in its agent kind's one state.
    pub fn active(&self) -> Result<engine::command::FactAsk, String> {
        Ok(engine::command::FactAsk::new(self.state_attribute(), base::fact::FactValue::text(base::text::parse("active").map_err(shown)?).map_err(shown)?, record::fact::Stance::Assert))
    }

    /// The start of a unit of the agent kind with its state and one fact; the engine issued its unit's id.
    pub fn starting(&self) -> Result<Starting, String> {
        Ok(self.agent_start()?.stating(self.active()?).stating(self.fact("a name")?))
    }

    /// The world as `agent` acts in it: a key of its own that names `agent` (design.md E1, a claim's agent is its signing key's
    /// agent), which this world's key begins on the wall through `writer`.
    pub async fn as_agent(&self, writer: &engine::writer::Writer, agent: Uuid) -> Result<Self, String> {
        let mut acting = self.clone();
        acting.key = id::issue();
        acting.secret = Self::fresh_secret();
        acting.agent = agent;
        let begins = self.command("begins the key of the acting agent", Vec::new())?.beginning_key(acting.origin_key()?.public());
        crate::outcome::ok(writer.apply(begins).await, "the act that begins the acting agent's key")?;
        Ok(acting)
    }

    /// The unit every value of the tests comes from (design.md, section 5: value enters only through a unit declared to owe).
    pub fn treasury(&self) -> Result<Uuid, String> {
        self.treasury.as_ref().map(Starting::unit).ok_or_else(|| String::from("the treasury is made when the wall is known"))
    }

    /// The command that starts the treasury: a command of its own, since a command holds one primitive (design.md 4.2).
    pub fn opens_treasury(&self) -> Result<Command, String> {
        Ok(self.command("starts the treasury", Vec::new())?.starting(self.treasury.clone().ok_or_else(|| String::from("the treasury is made when the wall is known"))?))
    }

    /// A command that sends `starting`, which keeps its issued id: sent twice, it starts the same unit twice.
    pub fn starts(&self, starting: &Starting) -> Result<Command, String> {
        Ok(self.command("start", Vec::new())?.starting(starting.clone()))
    }
}
