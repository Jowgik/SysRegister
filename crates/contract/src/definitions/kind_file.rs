//! Is one kind as the file writes it.

use crate::definitions::access_word::AccessWord;
use crate::definitions::atom_word::AtomWord;
use crate::definitions::fact_file::FactFile;
use crate::definitions::link_def::LinkFile;
use crate::definitions::unique_file::UniqueKeyFile;
use crate::definitions::{rule_def, transaction_def};
use crate::{membership_def, trigger_def};
use serde::Deserialize;

/// One step of a kind's state as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepFile {
    pub(super) from: String,
    pub(super) to: String,
}

/// One kind as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindFile {
    pub(super) name: String,
    pub(super) atom: AtomWord,
    pub(super) access: AccessWord,
    pub(super) state: String,
    pub(super) first: String,
    pub(super) steps: Vec<StepFile>,
    pub(super) facts: Vec<FactFile>,
    /// The value an entity kind's units may hold: its sides and its measures. Absent, the kind declares none (`transaction_def`).
    pub(super) value: Option<transaction_def::ValueFile>,
    /// What a transaction kind's transactions may do. Written by a transaction kind alone (`transaction_def`).
    pub(super) effects: Option<Vec<transaction_def::EffectWord>>,
    /// What a membership kind's nodes hold: its states, its member states, its member kinds, a count rule per pair of states, and
    /// its pair rules. Written by a membership kind alone (`membership_def`).
    pub(super) membership: Option<membership_def::MembershipFile>,
    /// What an operation kind names: its parameters, its grant, its steps and the attributes its steps may state. Written by an
    /// operation kind alone (`operation_def`).
    pub(super) operation: Option<crate::operation_def::OperationFile>,
    /// What a trigger kind says: its origin (signed, scheduled or reacting), what each firing calls, and the facts a trigger of it
    /// states. Written by a trigger kind alone (`trigger_def`).
    pub(super) trigger: Option<trigger_def::TriggerFile>,
    /// What an entity kind's start joins: each link a field naming its target kind and its node kind. Absent, the kind declares no
    /// link (`link_def`; founder-rulings.md#place, 2026-12-01). Written by an entity kind alone.
    pub(super) links: Option<Vec<LinkFile>>,
    /// The rules an entity or an agent kind's units keep, each over the generic operators (`rule_def`; founder-rulings.md#atoms-and-units,
    /// 2026-12-01, "do it"), or the rules a membership kind keeps over its node (ADR 0020). Absent, the kind declares none. Written by an
    /// entity, an agent or a membership kind alone.
    pub(super) rules: Option<Vec<rule_def::RuleFile>>,
    /// The states the kind marks final (settled), in the order written. Written by an entity or an agent kind alone; absent, the
    /// kind marks none.
    pub(super) final_states: Option<Vec<String>>,
    /// The ordered lists of facts the kind marks unique together, in the order declared. Written by an entity or an agent kind
    /// alone; absent, the kind declares none.
    pub(super) unique: Option<Vec<UniqueKeyFile>>,
}

impl KindFile {
    /// The fact the kind's state is stated by, when the kind lists it.
    pub(super) fn state_fact(&self) -> Option<&FactFile> {
        self.facts.iter().rfind(|fact| fact.name == self.state)
    }

    /// The kind's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The links the kind writes, in the order the file writes them; none when it writes none.
    pub(crate) fn link_files(&self) -> impl Iterator<Item = &LinkFile> {
        self.links.iter().flatten()
    }

    /// The final (settled) states the kind marks, in the order written; none when it marks none.
    pub fn final_states(&self) -> impl Iterator<Item = &str> {
        self.final_states.iter().flatten().map(String::as_str)
    }
    /// The unique keys the kind writes, in the order the file writes them; none when it writes none.
    pub fn unique_keys(&self) -> impl Iterator<Item = &UniqueKeyFile> {
        self.unique.iter().flatten()
    }
}
