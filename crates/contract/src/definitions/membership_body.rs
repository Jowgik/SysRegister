//! Makes the body of a membership kind.

use crate::definitions::kind_file::KindFile;
use crate::definitions::whole_file::Definitions;
use crate::definitions::{Fault, rule_def};
use crate::names::Names;
use base::id::Uuid;
use operators::rule::Rule;
use unit::records::Sensitivity;
use unit::shelf::Class as KindClass;

impl Definitions {
    /// The body of a membership kind and its class, made by the membership atom's own door
    /// (`membership_def::MembershipFile::compile_ruled`): the file's membership part states the node's states, its member states, its
    /// member kinds, a count rule per pair and its pair rules, the node's other facts are the kind's facts beside its state, and the
    /// kind's rules are the rules over the node (ADR 0020).
    ///
    /// # Errors
    /// `ShapeWrong` when a membership kind states no membership part; `FactNameMalformed` for a fact's name; a rule's fault
    /// (`RuleFile::rule`); the unit crate's own refusal, passed whole.
    pub(super) fn membership(kind: &KindFile, names: &Names, state: Uuid, marked: Sensitivity) -> Result<(KindClass, Vec<u8>), Fault> {
        let part = kind.membership.as_ref().ok_or(Fault::ShapeWrong)?;
        let mut facts: Vec<(Uuid, Sensitivity)> = Vec::new();
        for fact in kind.facts.iter().filter(|fact| fact.name != kind.state) {
            facts.push((names.attribute(&fact.name).map_err(|refused| refused.fault())?, fact.mark()));
        }
        let listed = rule_def::listed(&kind.facts);
        let rules = kind.rules.iter().flatten().map(|rule| rule.rule(&listed, names)).collect::<Result<Vec<Rule>, Fault>>()?;
        let body = part.compile_ruled(state, marked, kind.access.access(), &facts, rules).map_err(Fault::Kind)?;
        Ok((KindClass::Membership, body))
    }
}
