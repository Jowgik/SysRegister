//! An act judged and within its grants.

use super::judged_act::JudgedAct;
use crate::cause::Cause;
use crate::command::Content;
use crate::declaration::fact::CheckedFacts;
use crate::grant::{Decision, Row};
use crate::plan::Plan;
use base::id::Uuid;
use base::mark::Read;
use record::start::Start;
use std::collections::BTreeMap;

/// The rows of an applied act the kinds judged and the scopes of its grants hold, with the facts its action states: made only by `of`,
/// from a `JudgedAct`, and the only form in which `Decided::Applied` holds rows, so rows neither judged nor granted do not reach the
/// sheet.
#[derive(Debug, Clone)]
pub struct GrantedAct {
    rows: Box<Plan>,
    facts: CheckedFacts,
}

impl GrantedAct {
    /// The rows of `judged`, the act of `content` whose action states `facts`, held to the scopes of the grants `decision` was made under (docs/design.md 4.3, 4.5),
    /// each found among `held`, the grants the agent holds, or `own`, those the act gives it. `erased` is the starts of the units the act
    /// erases.
    ///
    /// # Errors
    /// The gate's refusal when `decision` withholds; `NotGranted` for a grant among neither; the refusal of `Clauses::judge` for an act
    /// beyond a clause.
    pub(super) fn of(judged: JudgedAct, content: &Content, facts: CheckedFacts, decision: &Decision, held: &BTreeMap<Uuid, &Row<Read>>, own: &BTreeMap<Uuid, Row>, erased: &[Start<Read>]) -> Result<Self, Cause> {
        let scopes = match decision {
            Decision::Held { grants } => Decision::scopes(grants, held, own).map_err(Cause::of_node)?,
            Decision::Withheld(withheld) => return Err(Cause::of_node(withheld.clone())),
        };
        for scope in scopes {
            scope.judge(content, judged.act(), erased)?;
        }
        Ok(Self { rows: Box::new(judged.into_rows()), facts })
    }

    /// The act's rows.
    pub(super) fn rows(&self) -> &Plan {
        &self.rows
    }

    /// The facts the act's action states.
    pub(super) const fn facts(&self) -> &CheckedFacts {
        &self.facts
    }
}
