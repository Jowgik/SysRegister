//! The building of a plan from a command's content.

use crate::cause::Cause;
use crate::command::{Content, Starting};
use crate::declaration::Terms;
use crate::declaration::fact::CheckedFact;
use crate::halt::Halt;
use crate::keyed::Keyed;
use crate::keys::WrapKey;
use crate::kind_rules::kinds::{HeldKind, WallKinds};
use crate::memory::Memory;
use crate::plan::bounded::Bounded;
use crate::plan::group::Group;
use crate::plan::nodes_held::NodesHeld;
use crate::plan::whole::Plan;
use base::id::Uuid;
use node::State as NodeState;
use node::link::Linked;
use record::fact::Statement;
use record::line::Lines;
use record::start::{Born, Start};
use record::state::{Changes, Last, VersionRow};
use std::collections::{BTreeMap, BTreeSet};
use transaction::{Header, Transaction, Trigged};
use trigger::Proven;

impl Plan {
    /// Every row of the command `act` holds under its ceilings, under the proven `trigger` at `time`, each checked by its unit's
    /// own function.
    ///
    /// # Errors
    /// `Halt::Rule` with the cause when a rule of a unit refuses the command, in this order: the transaction's own parse
    /// (its paths balance), a start of a unit that has one or that the command starts twice, a path naming a unit with no start, then each start
    /// and each change, a unit with no start included, as its unit's functions check it. `Halt::Engine` when the database or the engine fails.
    /// `kinds` is the one view of the kinds the wall holds once the act applies, the view the judge reads: each start is held to the
    /// required facts of the kind it is started under there.
    pub(crate) fn build(memory: &Memory, kinds: &WallKinds, trigger: &Proven, act: Bounded<'_>, time: i64, wrap: &WrapKey) -> Result<Self, Halt> {
        let Bounded { content: command, changes } = act;
        let wall = trigger.wall();
        // The attributes the kinds in force mark sensitive: the write path seals a fact of any of them (design.md section 10).
        let sensitive = memory.kinds().sensitive_attributes();
        let transaction =
            Transaction::<Cause, base::mark::Lent>::applied(&Trigged::by(trigger), command.transaction(), command.reason(), time, command.transaction_kind()?, changes)?;
        let groups = Group::units(command.changes());
        let node_groups = Group::nodes(command.changes());
        let declared = memory.declare(transaction.header(), command)?;
        let keyed = Keyed::of(transaction.header(), command, memory)?;

        let existing = Start::held(wall, memory.starts_among(&Self::units_named(command, &transaction, &groups)))?;

        Self::handed(memory, trigger.agent(), command, &existing, wall)?;
        Self::link_targets(command, &existing, wall)?;
        let starting: Vec<Uuid> = command.starts().iter().map(Starting::unit).collect();
        existing.vacant(wall, &starting)?;
        let mut known: Vec<Uuid> = existing.units();
        known.extend(&starting);
        transaction.connected(&known)?;

        Self::yours(memory, trigger.agent(), command, &transaction, &existing, &groups, &node_groups)?;

        let started: BTreeSet<Uuid> = starting.iter().copied().collect();
        let grouped: BTreeSet<Uuid> = groups.iter().map(|group| group.id).collect();
        let mut lines = Lines::begin();
        let mut plan = Self {
            transaction,
            starts: Vec::new(),
            facts: Vec::new(),
            holdings: Vec::new(),
            versions: Vec::new(),
            held: Vec::new(),
            declared,
            keyed,
            linked: Linked::none(),
        };
        let terms = Self::terms_for(memory, wall, command, &groups, &node_groups).map_err(Halt::Rule)?;
        // A unit holds value only in a measure its wall declares (JG068): every path's measure is held to the declarations.
        for path in plan.transaction.paths() {
            terms.holds(path.measure())?;
        }

        let start_facts = Self::stated_by_starts(memory, kinds, command, &terms, wall, &groups)?;

        // The one source of a holding's change: the nets of the transaction's paths. Every holding row of the act is derived
        // here, from them and from what each unit held before, held to each unit's own sides after all the paths.
        let holdings = Self::derived(memory, wall, &plan.transaction, command, &existing, &mut lines)?;

        for (starting, statements) in command.starts().iter().zip(&start_facts) {
            let (header, tx) = (plan.transaction.header(), plan.transaction.header().id());
            let statements: Vec<Statement> = statements.iter().cloned().map(|statement| Self::sealed_fact(statement, &sensitive, wrap, header, starting.unit())).collect::<Result<Vec<Statement>, Halt>>()?;
            let started = Start::begin(header.wall(), tx, starting.unit(), Born::of(starting.sides(), starting.kind().clone()), &mut lines, &statements, &holdings)?;
            let version = VersionRow::following(&Last::Never, started.changes(), header.wall(), tx, header.time())?;
            let (start, changes) = started.into_parts();
            let (facts, rows) = changes.into_rows();
            plan.starts.push(start);
            plan.facts.extend(facts);
            plan.holdings.extend(rows);
            plan.versions.push(version.row());
            plan.held.push(version);
        }

        // A unit the act changes by a fact, and every other unit a path changed: each is one version. A unit the act starts has its
        // one version from its start above, the facts a later part of the act states of it among them (`stated_by_starts`).
        let mut changed: Vec<(Uuid, Vec<Statement>)> = Vec::new();
        for group in groups.iter().filter(|group| !started.contains(&group.id)) {
            let checked = group.facts.iter().map(|ask| ask.statement(&terms)).collect::<Result<Vec<Statement>, _>>()?;
            let statements = checked.into_iter().map(|statement| Self::sealed_fact(statement, &sensitive, wrap, plan.transaction.header(), group.id)).collect::<Result<Vec<Statement>, Halt>>()?;
            changed.push((group.id, statements));
        }
        for (unit, _rows) in holdings.by_unit() {
            if !started.contains(&unit) && !grouped.contains(&unit) {
                changed.push((unit, Vec::new()));
            }
        }
        for (unit, statements) in &changed {
            let start = existing.found(wall, *unit)?;
            let header = plan.transaction.header();
            let made = Changes::of(start, header.wall(), header.id(), &mut lines, statements, &holdings)?;
            let last = memory.last_version(*unit)?;
            let version = VersionRow::following(&last, &made, header.wall(), header.id(), header.time())?;
            let (facts, rows) = made.into_rows();
            plan.facts.extend(facts);
            plan.holdings.extend(rows);
            plan.versions.push(version.row());
            plan.held.push(version);
        }
        if !command.links().is_empty() {
            // Each fact a node begun is asked to state becomes the checked fact it takes by the one check, or refuses the act,
            // before the request is decided against what stands. A sensitive value is sealed under the node's own key by the
            // same `sealed_node_fact` that seals a fact the act changes, so the begun node's rows hold no plaintext.
            let node_terms = memory.node_terms(wall, &command.links().begun_facts()).map_err(Halt::Rule)?;
            let standing = memory.found(command.links(), &starting);
            let header = plan.transaction.header();
            plan.linked = command
                .links()
                .clone()
                .admit_with_node(&standing, memory.roster(), header.wall(), header.id(), header.time(), |node, ask| {
                    Self::sealed_node_fact(node_terms.node_fact(ask).map_err(Halt::from)?, &sensitive, wrap, wall, header.id(), node)
                })?;
        }
        // A structural node whose facts the command changes: its next version, after its last, each fact held to its
        // declaration by the same check as a unit's (Decided 2026-11-14b, C), and its facts changed by what the act leaves of
        // them, as a unit's are (`Self::changed`). The act takes the versions with its links.
        if !node_groups.is_empty() {
            let states = Self::node_states(memory, plan.transaction.header(), &node_groups, &terms, &sensitive, wrap)?;
            plan.linked = std::mem::replace(&mut plan.linked, Linked::none()).changing(states);
        }
        Self::restated(memory, wrap, command.starts(), &groups)?;
        VersionRow::in_sealed_order(&mut plan.versions);
        Ok(plan)
    }

    /// The next version of each node of `groups`, after its last, with the facts the act changes of it.
    ///
    /// # Errors
    /// `Halt::Rule` for a node the wall does not hold or a fact that breaks its declaration; `Halt::Engine` when a fact cannot be sealed.
    fn node_states<M>(memory: &Memory, header: &Header<Cause, M>, groups: &[Group], terms: &Terms, sensitive: &BTreeSet<Uuid>, wrap: &WrapKey) -> Result<Vec<NodeState<CheckedFact>>, Halt> {
        let ids: Vec<Uuid> = groups.iter().map(|group| group.id).collect();
        let held = NodesHeld::of(memory.node_rows_of(&ids));
        let mut states = Vec::with_capacity(groups.len());
        for group in groups {
            let node = held.of_id(group.id).map_err(|refusal| Halt::Rule(Cause::of_node(refusal)))?;
            let statements = group.facts.iter().map(|ask| Self::sealed_node(ask, terms, sensitive, wrap, header, group.id)).collect::<Result<Vec<node::fact::Statement<CheckedFact>>, Halt>>()?;
            let state = NodeState::following(&node.header, &node.last, header.wall(), header.id(), header.time(), statements)
                .map_err(|refusal| Halt::Rule(Cause::of_node(refusal)))?;
            Self::changed(&group.facts, |attribute| Ok(node.held(attribute)))?;
            states.push(state);
        }
        Ok(states)
    }

    /// Every unit the act names, once and in order: those of its paths, its starts, its expansions, its links and its changes.
    fn units_named(command: &Content, transaction: &Transaction<Cause, base::mark::Lent>, groups: &[Group]) -> Vec<Uuid> {
        let mut named: Vec<Uuid> = Vec::new();
        for path in transaction.paths() {
            named.push(path.from());
            named.push(path.to());
        }
        named.extend(command.starts().iter().map(Starting::unit));
        named.extend(command.expansions().iter().map(crate::command::Expanded::target));
        named.extend(command.units_named());
        named.extend(groups.iter().map(|group| group.id));
        named.sort();
        named.dedup();
        named
    }

    /// The facts each started unit is written with, in the order of the starts: those its start states and those the act's changes of it,
    /// `groups`, state after (`changed_from`), each held to what the wall declares, and what they leave to what its kind requires.
    ///
    /// # Errors
    /// `Halt::Rule` for a fact that breaks its declaration, a kind the wall does not hold, or a required fact the act leaves out.
    fn stated_by_starts(memory: &Memory, kinds: &WallKinds, command: &Content, terms: &Terms, wall: Uuid, groups: &[Group]) -> Result<Vec<Vec<Statement>>, Halt> {
        let required = if command.starts().is_empty() { Vec::new() } else { memory.required_facts(wall).map_err(Halt::Rule)? };
        let later: BTreeMap<Uuid, &Group> = groups.iter().map(|group| (group.id, group)).collect();
        let mut stated: Vec<Vec<Statement>> = Vec::new();
        for starting in command.starts() {
            // A fact a start states is held to what the wall declares, and so is one a later part of the act states of the unit.
            let begun = starting.facts().iter().map(|ask| ask.statement(terms)).collect::<Result<Vec<Statement>, _>>()?;
            let statements = match later.get(&starting.unit()) {
                Some(group) => Self::changed_from(begun, group.facts.iter().map(|ask| ask.statement(terms)).collect::<Result<Vec<Statement>, _>>()?),
                None => begun,
            };
            // A start states the required facts its own kind describes, never another kind's (founder, 2026-12-01: "so, you bring a
            // 11-12 pre kind ruling as a blocker?"): the kind it is started under, read once from the kinds in force.
            let kind = kinds.resolved(starting.kind()).map_err(|rule| Halt::Rule(Cause::Kind(rule)))?;
            let own: BTreeSet<Uuid> = kind.named_attributes().into_iter().collect();
            let needed: Vec<Uuid> = required.iter().filter(|attribute| own.contains(attribute)).copied().collect();
            Self::requires(&needed, &statements)?;
            stated.push(statements);
        }
        Ok(stated)
    }

    /// The statements a started unit's one version holds: `begun`, those its start states, each replaced by the statement of its attribute
    /// among `later`, those the act states of the unit after. A unit has one version an act, and a version states an attribute once, so
    /// what stands is what the act leaves. Only a start's statement gives way, and only one of it: an attribute the start or the changes
    /// state twice is still stated twice, which the start refuses (`FactAttributeRepeated`) as a change of any unit does.
    fn changed_from(begun: Vec<Statement>, later: Vec<Statement>) -> Vec<Statement> {
        let mut giving_way: BTreeSet<Uuid> = later.iter().map(Statement::attribute).collect();
        begun.into_iter().filter(|statement| !giving_way.remove(&statement.attribute())).chain(later).collect()
    }
}
