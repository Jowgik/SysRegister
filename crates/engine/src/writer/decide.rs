//! Decides what an act's transaction comes to.

use super::applying::Applying;
use super::decided::Decided;
use super::granted_act::GrantedAct;
use super::judged_act::JudgedAct;
use crate::cause::Cause;
use crate::command::refusal::ReadRefusal;
use crate::command::{Command, Content, Declare, Stands};
use crate::declaration::fact::CheckedFact;
use crate::grant::{Decision, GrantNodes, Request};
use crate::halt::Halt;
use crate::keys::WrapKey;
use crate::kind_rules::act_plan::ActPlan;
use crate::kind_rules::ending::EndRefusal;
use crate::kind_rules::kinds::{JudgedUnder, WallKinds};
use crate::plan::{Admitted, Bounded, Plan};
use crate::refusal::Refusal;
use crate::timed::Timed;
use action::operation::{Called, Operation};
use base::id::Uuid;
use base::mark::{Lent, Read};
use std::collections::BTreeMap;
use trigger::Proven;
use unit::shelf::Version;
use unit::triggers::Trigger;

impl Applying {
    /// What the act's transaction comes to: its plan, built and checked by the units' own functions, with the facts its
    /// action states and `stated`, the facts its node states, or the refused transaction a rule's refusal records, which keeps
    /// no fact of them. The action's facts are held to the wall's declarations by the one check, and a fact refused refuses
    /// the act. The gate reads the grant nodes the agent is a member of and whether the wall holds any from memory, in the
    /// writer's turn (docs/design.md, section 6, step 4). A failure of the engine is the `Err` and the whole command is rolled
    /// back.
    pub(super) fn decide(&self, trigger: &Proven, command: &Command, content: &Content, time: i64, stated: Vec<CheckedFact>, wrap: &WrapKey) -> Result<Decided, Refusal> {
        let (memory, sealer) = (&self.memory, self.anchor.key());
        let acting = super::acting::acting_meta(trigger, memory)?;
        let role = acting.as_ref().map(trigger::key::KeyMeta::role);
        let held = &memory.held_by(trigger.agent());
        let founded = memory.founded();
        let called = content.called_under(memory.kinds());
        // The data step of a move is held to the grant of each primitive its changes use, beside the move's own: those grants are
        // needed by the same gate and recorded with the act's other grants, as are those of a call whose expansion varies (ADR 0018).
        let needed = content.needed(memory.kinds());
        let given = Self::given(memory, content, trigger.agent());
        let given = given.as_slice();
        // A node's facts need the State grant when a primitive act states them. A call of fixed steps is decided by the grant its kind
        // names alone: the nodes its expansion begins, and their facts, are the kind's (design.md 4.5: "An act needs the grant for the
        // operation called. Grants at lower levels are not implied and not required"). One whose steps vary has State in `needed` when a
        // node it begins states a fact (`Part::needs`).
        let begun = match content.calling_kind() {
            crate::command::Realized::Kind(_call) => Vec::new(),
            crate::command::Realized::Generic => content.links().begun_facts(),
        };
        let begun = begun.as_slice();
        // The grants the act creates after founding, as the gate holds them and those it gives to the giver's own grants, its read
        // grants among them (ADR 0009: "an agent may grant only what it holds"). An act that gives no grant reads no read grant.
        let created = content.created();
        let reads = if created.is_empty() && given.is_empty() { Vec::new() } else { memory.read_grants_of(trigger.agent()) };
        let reads = reads.as_slice();
        // The gate comes first for every act that is not a founding act: who may act is decided before anything the act states
        // is looked at. A founding act reads the grants it begins itself, so it is decided once its request is admitted.
        let first = Decision::decide::<Read, Lent>(called.clone(), &needed, held, &BTreeMap::new(), founded.clone(), role, &Request::of(given, begun, &created, reads));
        let refuse = |cause: Cause, decision: Decision| Ok(Decided::Refused(Self::refusal(trigger, content, time, cause)?, decision));
        if (founded == GrantNodes::Present || !matches!(called, Called::One(Operation::Found)))
            && let Decision::Withheld(withheld) = &first
        {
            return refuse(Cause::of_node(withheld.clone()), first);
        }
        // The wall's platform administration agent is held to its two rules before anything the act states is looked at
        // (`Applying::administered`): one per wall, and its keys begun only on a wall whose every other key ended.
        if let Err(refused) = self.administered(trigger, content) {
            return refuse(Cause::Trigger(refused), first);
        }
        // The ceilings of one act (Decided 2026-11-15d, 1) are held before anything it states is checked: an act over one is
        // refused with its code and writes nothing but its refusal, and no plan of it is built (`Bounded` is what a plan takes).
        let bounded = match Bounded::of(memory, trigger.wall(), content) {
            Ok(bounded) => bounded,
            Err(Halt::Rule(cause)) => return refuse(cause, first),
            Err(Halt::Engine(failure)) => return Err(failure),
        };
        // What the act read must still stand (docs/design.md section 2): a unit it read that another act changed since refuses it here, in the
        // writer's turn, before anything it states is looked at.
        match content.moved_since_read(trigger.wall(), |unit| memory.last_version(unit)) {
            Ok(Stands::Moved(_unit)) => return refuse(Cause::Read(ReadRefusal::Moved), first),
            Ok(Stands::AsRead) => {}
            Err(chain) => return refuse(Cause::of_record(chain), first),
        }
        // A kind whose recorded end has come at this act's own recorded time is retired (design.md 4.7): its units and their history stay
        // readable, and an act that starts or changes one is refused whole, each named with its kind and the day it retired.
        match memory.retired_in(command, content, time) {
            Ok(retired) if retired.is_empty() => {}
            Ok(_retired) => return refuse(Cause::Ended(EndRefusal::KindRetired), first),
            Err(cause) => return refuse(cause, first),
        }
        // Every fact an erasure names is one a kind in force marks sensitive, or the act is refused whole and recorded, and no key is
        // destroyed (ADR 0012, Enforcement): the one check of `Erasure`, as a caller's erasure is held to.
        let erasing = if content.erasures().is_empty() {
            Vec::new()
        } else {
            let marked = memory.kinds().sensitive_attributes();
            match content.erasures().iter().map(|erasure| erasure.judged(&marked)).collect::<Result<Vec<_>, _>>() {
                Ok(held) => held,
                Err(refused) => return refuse(Cause::Erase(refused), first),
            }
        };
        let erased: Vec<Uuid> = content.erasures().iter().map(crate::keys::Erasure::unit).collect();
        let erased = memory.starts_among(&erased);
        // The version an act carries is read before anything it states is admitted: a class no crate names is `ClassUnknown` (JG1201)
        // before any other value of the act's facts is parsed, whatever type the act states the other carried facts in.
        let reading = match content.carried_in(memory) {
            Ok(reading) => reading,
            Err(cause) => return refuse(cause, first),
        };
        let action_facts = match memory.admitted(trigger.wall(), content.action_facts()) {
            Admitted::Checked(checked) => checked,
            Admitted::Refused(cause) => return refuse(cause, first),
        };
        // An act that carries a kind version is judged first: a project's declaring act by the next version of its kind, a wall's move
        // by the version it moves to (it may skip versions) and refused while a unit of the wall breaks it. The act's own units are then
        // planned and judged by the kinds the wall holds once the act applies, so the founding act can carry the kind its first agent
        // is started under, and a start is held to the required facts of that kind (founder, 2026-12-01: "so, you bring a 11-12 pre
        // kind ruling as a blocker?").
        // A move to a trigger kind's version is taken by the wall's trigger kinds too, judged below with the kinds it declares.
        let moved_trigger = reading.as_ref().and_then(crate::kind_rules::carried::Carried::moved_trigger).cloned();
        let carried = match Self::carried_kinds(memory, trigger.agent(), reading, content, time, sealer) {
            Ok(carried) => carried,
            Err(cause) => return refuse(cause, first),
        };
        let under = carried.judged_under(memory.kinds());
        let kinds = under.kinds();
        match Plan::build(memory, kinds, trigger, bounded, time, wrap) {
            Ok(plan) => {
                // Every act is judged by the kinds its units are realized under (founder, 2026-11-17: "kinds must be enforced by the
                // writer. speed first."), from memory, before it is written; an act that breaks its unit's kind is refused with the
                // kind's own code.
                let judged = match self.act_planned(trigger, command, content, &under, time, wrap).and_then(|act| JudgedAct::of(plan, act, content, &carried, memory)) {
                    Ok(judged) => judged,
                    Err(cause) => return refuse(cause, first),
                };
                let after = match self.timed_after(trigger.wall(), content, moved_trigger.as_ref(), kinds, time) {
                    Ok(after) => after,
                    Err(cause) => return refuse(cause, first),
                };
                let own = content.granted_to(trigger);
                let decision = Decision::decide(called, &needed, held, &own, founded, role, &Request::of(given, begun, &created, reads));
                // The grants the act is decided under limit it to their scopes (docs/design.md 4.3, 4.5): an act beyond any clause is
                // refused here, after the kinds have judged it, by the one owner of the scope check, `Clauses::judge`.
                match GrantedAct::of(judged, content, action_facts, &decision, held, &own, &erased) {
                    Ok(granted) => Ok(Decided::Applied(granted, stated, decision, carried, after, erasing)),
                    Err(beyond) => refuse(beyond, decision),
                }
            }
            Err(Halt::Engine(failure)) => Err(failure),
            Err(Halt::Rule(cause)) => refuse(cause, first),
        }
    }

    /// The act as the judge reads it, under `under`, the kinds in force after it: not judged yet (`JudgedAct::of`).
    ///
    /// # Errors
    /// The cause of the first rule the act breaks: its trigger's kind, a part of its plan, or an operation it calls below the one it
    /// names.
    fn act_planned(&self, trigger: &Proven, command: &Command, content: &Content, under: &JudgedUnder<'_>, time: i64, wrap: &WrapKey) -> Result<ActPlan, Cause> {
        let trigger_kind = self.timed.trigger_kind(command).map_err(Cause::Kind)?;
        // The rules read the facts the units state with each sensitive value opened (`Opening`), never the sealed bytes the rows hold.
        let act = ActPlan::judged_under(content, &crate::opening::Opening::of(&self.memory, wrap), under, time)?
            .by(trigger.agent())
            .triggered(trigger.facts().iter().map(base::fact::Fact::attribute).collect(), trigger_kind)
            .stating(content.action_attributes(), content.transaction_attributes(), content.transaction_kind_named().map(record::start::Under::clone));
        // Each operation kind the call reaches below the one it names is judged by its own time guards too.
        Ok(act.nesting(content.called_below(under.kinds()).map_err(Cause::Kind)?))
    }

    /// The trigger kinds the wall holds once the act applies.
    ///
    /// # Errors
    /// The cause of a move to a trigger kind's version the wall cannot take, or of a fact declared again that breaks a scheduled kind
    /// due by it.
    fn timed_after(&self, wall: Uuid, content: &Content, moved_trigger: Option<&Version<Trigger>>, kinds: &WallKinds, time: i64) -> Result<Timed, Cause> {
        // A wall takes a trigger kind only by its move act (founder, 2026-12-17: "I don't see any reason to keep old door"): an
        // act through the retired door was refused where its declarations are planned (`Declared::declare`, JG1451). The wall's
        // automation agent is known from its founding act, once.
        let mut after = self.timed.founded(content);
        // A wall's move to a trigger kind's version is judged as a declaration is, against the kinds the wall holds once the
        // move applies: its due attribute a time, its automation agent and its call (`Timed::moved_under`).
        if let Some(version) = moved_trigger {
            crate::timed::due_holds(version.body(), |attribute| self.memory.terms(wall, &[attribute], &[]))?;
            after = after.moved_under(version, time, kinds).map_err(Cause::Kind)?;
        }
        // A fact declared again while a scheduled kind is due by its attribute is held to that kind here, with the other kind
        // rules, before anything is written. A measure holds to no trigger kind, and the retired door was refused at the plan.
        let facts_declared = content.declarations().iter().filter_map(|declaration| match declaration {
            Declare::Fact(declared) => Some(declared),
            Declare::Measure(_) | Declare::Kind(_) => None,
        });
        for declared in facts_declared {
            after.admits(declared).map_err(Cause::Kind)?;
        }
        Ok(after)
    }
}
