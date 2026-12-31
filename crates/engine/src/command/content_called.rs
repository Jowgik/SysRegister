//! The operation a content calls.

use crate::cause::Cause;
use crate::command::changing::Changing;
use crate::command::content::Content;
use crate::command::founds::Founds;
use crate::command::keying::Keying;
use crate::command::realized::Realized;
use crate::grant;
use crate::kind_rules::kinds::{HeldKind, WallKinds};
use crate::kind_rules::refusal::Rule;
use action::operation::{Called, Operation};
use record::fact::Stance;
use record::start::Under;
use std::collections::BTreeSet;

impl Content {
    /// What an act that begins grant nodes calls: `Operation::Grant` when it does nothing else (its grant nodes alone: a read grant's
    /// reach is its scope, stored on its grant node), and no operation otherwise.
    fn grant_call(&self) -> Called<Cause> {
        let alone = self.changes.is_empty()
            && self.moves.is_empty()
            && self.declarations.is_empty()
            && self.endings.is_empty()
            && self.keyings.is_empty()
            && self.links.steps().is_empty()
            && self.starts.is_empty();
        if alone { Called::One(Operation::Grant) } else { Called::NoSingleOne }
    }

    /// The primitives the content's changes use: State for a fact asserted, Retract for one taken back.
    fn changed_by(&self) -> BTreeSet<Operation> {
        self.changes
            .iter()
            .flat_map(Changing::facts)
            .map(|fact| match fact.stance() {
                Stance::Assert => Operation::State,
                Stance::Retract => Operation::Retract,
            })
            .collect()
    }

    /// The grants the data step of a move needs beside the move's own (founder, 2026-11-27: a move may carry acts on the wall's own
    /// units, judged and written with it as one act): the primitives its changes use, none for an act that carries no kind version,
    /// whose changes are its own primitives (`used`).
    fn data_step(&self) -> BTreeSet<Operation> {
        if self.carries_kind() { self.changed_by() } else { BTreeSet::new() }
    }

    /// Every grant the act needs beside the grant of the operation it calls: those of a move's data step, and those of a call whose
    /// expansion varies, which needs the grant of each primitive it expands to and of each operation kind it reaches (ADR 0018, Grants;
    /// `Flat::grants`). The gate reads them beside the called operation's own (`Decision::decide`), so none stands in for another and
    /// each one used is recorded with the act.
    pub(crate) fn needed(&self, kinds: &WallKinds) -> BTreeSet<Operation> {
        let mut needed = self.data_step();
        if let Realized::Kind(naming) = &self.calling {
            match naming.flat(kinds) {
                Ok(flat) => needed.extend(flat.grants().iter().cloned()),
                // The call names nothing the wall can expand: `called_under` gives the same refusal, whole, as `Called::Unheld`, and the
                // gate withholds that whatever is needed.
                Err(_unheld) => {}
            }
        }
        needed
    }

    /// The operation kinds a call reaches below the one it names, each at the version in force, in the order of their names; none for a
    /// content that calls no kind.
    ///
    /// # Errors
    /// The refusal of a call that cannot be expanded (`Naming::flat`); `OperationNotHeld` for a kind the wall does not hold.
    pub(crate) fn called_below(&self, kinds: &WallKinds) -> Result<Vec<Under>, Rule> {
        match &self.calling {
            Realized::Kind(naming) => naming.flat(kinds)?.nested().iter().map(|name| kinds.in_force(name).ok_or(Rule::OperationNotHeld)?.under()).collect(),
            Realized::Generic => Ok(Vec::new()),
        }
    }

    /// The unit primitives the content uses, derived from the content and stated by no caller.
    fn used(&self) -> BTreeSet<Operation> {
        let mut used: BTreeSet<Operation> = BTreeSet::new();
        if !self.starts.is_empty() {
            let _new = used.insert(Operation::Start);
        }
        // The changes of an act that carries a kind version are its data step (`data_step`): the act is the move, and each change
        // is held to its own grant beside the move's, so they do not make the act one that calls none.
        if !self.carries_kind() {
            used.extend(self.changed_by());
        }
        if !self.moves.is_empty() {
            let _new = used.insert(Operation::Move);
        }
        // A node a start's link expands to is the start's own (design.md 4.1, 4.2: the writer expands an operation into the primitives
        // below it), so it is no join of the act; a node the caller begins or a join it asks is.
        for (_member, _node, step) in self.links.steps() {
            let _new = used.insert(match step {
                node::change::Step::Join => Operation::Join,
                node::change::Step::Leave => Operation::Leave,
            });
        }
        if self.links.begun().iter().any(|begun| !self.expanded.iter().any(|each| each.node == begun.id())) {
            let _new = used.insert(Operation::Join);
        }
        if !self.declarations.is_empty() {
            let _new = used.insert(Operation::Declare);
        }
        // An act whose action carries a kind version declares it or moves to it (design.md 4.7), so it is the operation Declare.
        if self.carries_kind() {
            let _new = used.insert(Operation::Declare);
        }
        if !self.endings.is_empty() {
            let _new = used.insert(Operation::End);
        }
        // An erasure destroys the keys of sensitive values: it is the operation Erase, its own grant (ADR 0012, founder ruling "own operation").
        if !self.erasures().is_empty() {
            let _new = used.insert(Operation::Erase);
        }
        for keying in &self.keyings {
            let _new = used.insert(match keying {
                Keying::Begin(_public) | Keying::Named { public: _public, meta: _ } => Operation::BeginKey,
                Keying::End(_key) => Operation::EndKey,
            });
        }
        used
    }

    /// What the caller's trigger claims the act calls: the one unit primitive its content uses, or the mixed set of the primitives
    /// it uses, or, when it names an operation kind (`Command::calling`), the grant it names. A claim, signed by an origin that
    /// holds no wall's kinds; the writer decides what the act calls from its own (`called_under`) and holds the trigger's action
    /// to it.
    pub(crate) fn called(&self) -> Called<Cause> {
        match self.founds {
            Founds::Wall | Founds::Automated(_) => return Called::One(Operation::Found),
            Founds::Not | Founds::Administers(_) => {}
        }
        if !self.grants.is_empty() {
            return self.grant_call();
        }
        match &self.calling {
            Realized::Kind(naming) => Called::One(naming.claimed()),
            Realized::Generic => self.called_by(&Realized::Generic),
        }
    }

    /// What the act calls (docs/design.md, section 4.2: "One act may carry one operation or a mixed set of unit primitives across
    /// units"), decided by the wall writer: the unit primitive its content uses, or the mixed set it uses, so the operations
    /// recorded are the operations done. A content that uses none calls none, unless it names an operation kind: then it calls the
    /// grant of the kind the wall holds, when it uses that kind's steps exactly; when the wall cannot call the kind as named,
    /// `Called::Unheld` with the kind rule's refusal, whole (`OperationNotHeld`, `OperationVersionNotInForce`, or the kind's own
    /// refusal of the arguments), the cause `expanded` records.
    pub(crate) fn called_under(&self, kinds: &WallKinds) -> Called<Cause> {
        match self.founds {
            Founds::Wall | Founds::Automated(_) => return Called::One(Operation::Found),
            Founds::Not | Founds::Administers(_) => {}
        }
        if !self.grants.is_empty() {
            return self.grant_call();
        }
        match &self.calling {
            Realized::Kind(naming) => match naming.resolve(kinds) {
                Ok(held) => self.called_by(&Realized::Kind(&held)),
                // The call's own refusal is kept whole with what the act called; the record stores it as it stores every cause.
                Err(unheld) => Called::Unheld(Cause::Kind(unheld)),
            },
            Realized::Generic => self.called_by(&Realized::Generic),
        }
    }

    /// What the act calls from the primitives its content uses and the kind it calls, if any: the one method both kinds of call are
    /// decided by, so a primitive call and a kind's call take the one gate (`Decision::decide`). A call of no kind is the one
    /// primitive used, a mixed set when it uses more than one, and none when it uses none.
    fn called_by(&self, calling: &Realized<&grant::Calling>) -> Called<Cause> {
        let used = self.used();
        match calling {
            Realized::Kind(kind) => kind.called(&used),
            Realized::Generic => {
                if used.is_empty() {
                    Called::NoSingleOne
                } else if let Some(only) = used.first() && used.len() == 1 {
                    Called::One(only.clone())
                } else {
                    Called::Many(used)
                }
            }
        }
    }
}
