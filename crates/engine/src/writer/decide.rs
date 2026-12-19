//! Decides what an act's transaction comes to.

use super::applying::Applying;
use super::decided::{Carries, Decided};
use crate::cause::Cause;
use crate::command::refusal::ReadRefusal;
use crate::command::{Command, Content, Declare, Stands};
use crate::declaration::fact::CheckedFact;
use crate::grant::{Decision, GrantNodes, Request};
use crate::halt::Halt;
use crate::keys::WrapKey;
use crate::kind_rules::act_plan::ActPlan;
use crate::plan::{Admitted, Bounded, Plan};
use crate::refusal::Refusal;
use action::operation::{Called, Operation};
use base::id::Uuid;
use base::mark::{Lent, Read};
use std::collections::BTreeMap;
use trigger::Proven;

impl Applying {
    /// What the act's transaction comes to: its plan, built and checked by the units' own functions, with the facts its
    /// action states and `stated`, the facts its node states, or the refused transaction a rule's refusal records, which keeps
    /// no fact of them. The action's facts are held to the wall's declarations by the one check, and a fact refused refuses
    /// the act. The gate reads the grant nodes the agent is a member of and whether the wall holds any from memory, in the
    /// writer's turn (docs/design.md, section 6, step 4). A failure of the engine is the `Err` and the whole command is rolled
    /// back.
    pub(super) fn decide(&self, trigger: &Proven, command: &Command, content: &Content, time: i64, stated: Vec<CheckedFact>, wrap: &WrapKey) -> Result<Decided, Refusal> {
        let (memory, timed, sealer) = (&self.memory, &self.timed, self.anchor.key());
        let held = &memory.held_by(trigger.agent());
        let founded = memory.founded();
        let called = content.called_under(memory.kinds());
        let given = Self::given(memory, content, trigger.agent());
        let given = given.as_slice();
        // A node's facts need the State grant when a primitive act states them. A call is decided by the grant its kind names alone:
        // the nodes its expansion begins, and their facts, are the kind's (design.md 4.5: "An act needs the grant for the operation
        // called. Grants at lower levels are not implied and not required").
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
        let first = Decision::decide::<Read, Lent>(called.clone(), held, &BTreeMap::new(), founded.clone(), &Request::of(given, begun, &created, reads));
        let refuse = |cause: Cause, decision: Decision| Ok(Decided::Refused(Self::refusal(trigger, content, time, cause)?, decision));
        if (founded == GrantNodes::Present || !matches!(called, Called::One(Operation::Found)))
            && let Decision::Withheld(withheld) = &first
        {
            return refuse(Cause::of_node(withheld.clone()), first);
        }
        // The data step of a move is held to the grant of each primitive its changes use, beside the move's own: the agent that may
        // declare a version may not thereby change a unit's facts.
        for operation in content.data_step() {
            let step = Decision::decide::<Read, Lent>(Called::One(operation), held, &BTreeMap::new(), founded.clone(), &Request::of(given, begun, &[], reads));
            if let Decision::Withheld(withheld) = &step {
                return refuse(Cause::of_node(withheld.clone()), step);
            }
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
        let carried = match Self::carried_kinds(memory, reading, content, time, sealer) {
            Ok(carried) => carried,
            Err(cause) => return refuse(cause, first),
        };
        let kinds = match &carried {
            Carries::Kinds(after) => after,
            Carries::Nothing => memory.kinds(),
        };
        match Plan::build(memory, kinds, trigger, bounded, time, wrap) {
            Ok(plan) => {
                // Every act is judged by the kinds its units are realized under (founder, 2026-11-17: "kinds must be enforced by the
                // writer. speed first."), from memory, before it is written; an act that breaks its unit's kind is refused with the
                // kind's own code.
                let trigger_kind = match timed.trigger_kind(command) {
                    Ok(kind) => kind,
                    Err(rule) => return refuse(Cause::Kind(rule), first),
                };
                // The rules read the facts the units state with each sensitive value opened (`Opening`), never the sealed bytes the rows hold.
                let act = match ActPlan::of(content, &crate::opening::Opening::of(memory, wrap), kinds, time).map(|act| act.by(trigger.agent()).triggered(trigger.facts().iter().map(base::fact::Fact::attribute).collect(), trigger_kind).stating(content.action_attributes(), content.transaction_attributes(), content.transaction_kind_named().map(record::start::Under::clone))) {
                    Ok(act) => act,
                    Err(cause) => return refuse(cause, first),
                };
                // A move that carries a data step has its steps judged by the version the wall leaves or the one it moves to
                // (`judge_moving`); any other act is judged by the kinds the wall holds once it applies.
                let judged = match &carried {
                    Carries::Kinds(after) if !content.changes().is_empty() => after.judge_moving(memory.kinds(), &act),
                    Carries::Kinds(_) | Carries::Nothing => kinds.judge(&act),
                };
                if let Err(cause) = judged {
                    return refuse(cause, first);
                }
                // A unit's mod of its kind, carried in its kind property (founder-rulings.md, 2026-11-19, "do A"), is judged against the
                // version in force of the kind it names, by that kind's own class, before the start that holds it is written.
                for starting in content.starts() {
                    if let Err(rule) = kinds.carried_mod(starting.unit(), starting.kind(), memory) {
                        return refuse(Cause::Kind(rule), first);
                    }
                }
                // A wall takes a trigger kind only by its move act (founder, 2026-12-17: "I don't see any reason to keep old door"): an
                // act through the retired door was refused where its declarations are planned (`Declared::declare`, JG1451). The wall's
                // automation agent is known from its founding act, once.
                let mut after = timed.founded(content);
                // A wall's move to a trigger kind's version is judged as a declaration is, against the kinds the wall holds once the
                // move applies: its due attribute a time, its automation agent and its call (`Timed::moved_under`).
                if let Some(version) = &moved_trigger {
                    if let Err(cause) = crate::timed::due_holds(version.body(), |attribute| memory.terms(trigger.wall(), &[attribute], &[])) {
                        return refuse(cause, first);
                    }
                    after = match after.moved_under(version, time, kinds) {
                        Ok(next) => next,
                        Err(rule) => return refuse(Cause::Kind(rule), first),
                    };
                }
                // A fact declared again while a scheduled kind is due by its attribute is held to that kind here, with the other kind
                // rules, before anything is written. A measure holds to no trigger kind, and the retired door was refused at the plan.
                let facts_declared = content.declarations().iter().filter_map(|declaration| match declaration {
                    Declare::Fact(declared) => Some(declared),
                    Declare::Measure(_) | Declare::Kind(_) => None,
                });
                for declared in facts_declared {
                    if let Err(rule) = after.admits(declared) {
                        return refuse(Cause::Kind(rule), first);
                    }
                }
                let own = content.granted_to(trigger.wall(), trigger.agent());
                let decision = Decision::decide(called, held, &own, founded, &Request::of(given, begun, &created, reads));
                let found = match &decision {
                    Decision::Held(found) => found.clone(),
                    Decision::Withheld(withheld) => return refuse(Cause::of_node(withheld.clone()), decision),
                };
                // The grant the act is decided under limits it to its scope (docs/design.md 4.3, 4.5): an act beyond a clause is refused here,
                // after the kinds have judged it, by the one owner of the scope check, `Scope::judge`.
                let judged = found.scope(held, &own).map_err(Cause::of_node).and_then(|scope| scope.judge(content, &act, &erased));
                if let Err(beyond) = judged {
                    return refuse(beyond, decision);
                }
                Ok(Decided::Applied(Box::new(plan), action_facts, stated, decision, carried, after, erasing))
            }
            Err(Halt::Engine(failure)) => Err(failure),
            Err(Halt::Rule(cause)) => refuse(cause, first),
        }
    }
}
