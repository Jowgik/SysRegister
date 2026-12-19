//! Door 1, rows written around the engine (design.md section 1, "enforced means a bypass has no effect", and E5; core-rules.md,
//! bars 1, 3 and 6: "a row changed or removed outside the engine is named by the seal", "a copy changed outside the engine is
//! named by the seal"). For each table of the record, a superuser outside the engine changes each column of the first and the
//! last row, removes each row, and adds a copy of a row with each column changed, one attack at a time and each undone before
//! the next. The database may refuse the statement with its own key, reference or check (a defense); when it takes it, the
//! verification must name the commit the row belongs to. A statement the database took and the verification did not name is a
//! fault, listed by table, column and attack.

use crate::common::{rows, run, shown};
use crate::scene::{Scene, built};
use crate::tamper::{Attacker, Landed, altered};
use action::Row as ActionRow;
use store::action::Column as ActionColumn;
use action::fact::Row as ActionFactRow;
use store::action::fact::Column as ActionFactColumn;
use engine::declaration::fact::{FactDeclarationRow, FactEndRow};
use store::declaration::fact::FactDeclarationColumn;
use store::declaration::end::Ends;
use engine::declaration::measure::{MeasureEndRow, MeasureRow};
use store::declaration::measure::MeasureColumn;
use base::id::Uuid;
use node::change::Change;
use store::node::change::Column as MembershipColumn;
use node::{Current as NodeCurrent, FactRow as NodeFactRow, Header as NodeHeader, VersionRow as NodeVersionRow};
use store::node::{Column as NodeColumn, CurrentColumn, FactColumn as NodeFactColumn, VersionColumn as NodeVersionColumn};
use record::fact::FactRow;
use store::record::fact::FactColumn;
use record::start::Start;
use store::record::start::StartColumn;
use record::state::VersionRow;
use store::record::state::VersionColumn;
use record::value::HoldingRow;
use store::record::value::HoldingColumn;
use store::stored::{Cell, Stored};
use transaction::fact::Row as TransactionFactRow;
use store::transaction::fact::Column as TransactionFactColumn;
use transaction::path::Row as PathRow;
use store::transaction::path::Column as PathColumn;
use store::transaction::Column as TransactionColumn;
use trigger::fact::Row as TriggerFactRow;
use store::trigger::fact::Column as TriggerFactColumn;
use trigger::Row as TriggerRow;
use store::trigger::Column as TriggerColumn;
use engine::recorded::row::{CommandColumn, CommandRow};
use engine::refusal::Refusal;
use engine::sealing::{BlockColumn, BlockRow};
use engine::grant::Row as GrantRow;
use store::grant::Column as GrantColumn;
use action::node::Row as ActNodeRow;
use store::action::node::Column as ActNodeColumn;
use trigger::key::KeyRow;
use store::trigger::key::KeyColumn;
use sea_query::Iden;
use seal::publish::Publication;
use transaction::Header;
use seal::verify::Finding;

/// What verifying said after the attacker's statement stood.
#[derive(Debug)]
enum Judged {
    /// Some finding names a commit the row belongs to.
    Named,
    /// Findings, none at a commit the row belongs to.
    Elsewhere(Vec<Finding<engine::refusal::Refusal>>),
    /// No finding: the verification takes the broken record for whole.
    Clean,
    /// The verification itself refused, with no finding: it names nothing.
    Errored(String),
}

/// What verifying says of the wall now, given the commits and the transactions the attacked row belongs to.
async fn judge(scene: &Scene, expected: &[i64], ids: &[Uuid]) -> Result<Judged, String> {
    Ok(match scene.lane.walls.verify(&scene.writer, &Publication::Nothing).await {
        Ok(report) => {
            let findings = report.findings();
            let names = |finding: &Finding<engine::refusal::Refusal>| match finding {
                Finding::<engine::refusal::Refusal>::TransactionNotSealed { transaction } => ids.contains(transaction),
                Finding::<engine::refusal::Refusal>::RepeatNotSealed { trigger } => ids.contains(trigger),
                Finding::<engine::refusal::Refusal>::RowOrphaned { key, .. } => ids.contains(key),
                Finding::<engine::refusal::Refusal>::WallPathOrphaned { transaction } => ids.contains(transaction),
                Finding::<engine::refusal::Refusal>::RowKeyUnreadable { .. } | Finding::<engine::refusal::Refusal>::WallPathUnreadable { .. } => false,
                Finding::<engine::refusal::Refusal>::RowChanged { .. }
                | Finding::<engine::refusal::Refusal>::RowRemoved { .. }
                | Finding::<engine::refusal::Refusal>::RowAdded { .. }
                | Finding::<engine::refusal::Refusal>::BlockChanged { .. }
                | Finding::<engine::refusal::Refusal>::BlockRemoved { .. }
                | Finding::<engine::refusal::Refusal>::SequenceGap { .. }
                | Finding::<engine::refusal::Refusal>::TailRemoved { .. }
                | Finding::<engine::refusal::Refusal>::CommitNotSealed { .. }
                | Finding::<engine::refusal::Refusal>::RowRefused { .. }
                | Finding::<engine::refusal::Refusal>::RowUnverifiable { .. }
                | Finding::<engine::refusal::Refusal>::MembershipRunBroken { .. }
                | Finding::<engine::refusal::Refusal>::WallPathChanged { .. }
                | Finding::<engine::refusal::Refusal>::WallRootChanged { .. } => matches!(finding.at(), seal::verify::At::Commit(commit) if expected.contains(&commit)),
            };
            if findings.is_empty() {
                Judged::Clean
            } else if findings.iter().any(names) {
                Judged::Named
            } else {
                Judged::Elsewhere(findings.to_vec())
            }
        }
        Err(refusal) => Judged::Errored(format!("{refusal:?}")),
    })
}

/// What a sweep of one table came to.
#[derive(Debug)]
struct Tally {
    /// The attacks the database refused by itself.
    defended: usize,
    /// The attacks the database took and the verification named at the row's commit.
    named: usize,
    /// The attacks the database took and the verification did not name: faults.
    faults: Vec<String>,
    /// The attacks the database took and the verification errored on, naming nothing: faults of the audit.
    errored: Vec<String>,
}

impl Tally {
    fn report(&self, table: &str) {
        eprintln!(
            "{table}: {} refused by the database, {} named by the seal, {} faults, {} where the verification itself errored",
            self.defended,
            self.named,
            self.faults.len(),
            self.errored.len()
        );
    }

    /// The test of the row the seal does not name: every attack the database took and verifying passed over.
    fn verdict(&self, table: &str) -> Result<(), String> {
        self.report(table);
        if self.faults.is_empty() { Ok(()) } else { Err(format!("FAULT in {table}: {} attacks the seal did not name:\n  {}", self.faults.len(), self.faults.join("\n  "))) }
    }

    /// The test of the row a unit cannot read: verifying must give a finding for it, never an error that names no commit.
    fn verdict_unreadable(&self, table: &str) -> Result<(), String> {
        if self.errored.is_empty() {
            Ok(())
        } else {
            Err(format!("FAULT in {table}: {} unreadable rows made verifying fail with no finding:\n  {}", self.errored.len(), self.errored.join("\n  ")))
        }
    }

    /// An attack the database took, and what verifying said of it.
    fn record(&mut self, judged: Judged, attack: &str) {
        match judged {
            Judged::Named => self.named = self.named.saturating_add(1),
            Judged::Elsewhere(findings) => self.faults.push(format!("{attack}: named only {findings:?}")),
            Judged::Clean => self.faults.push(format!("{attack}: no finding")),
            Judged::Errored(refusal) => self.errored.push(format!("{attack}: {refusal}")),
        }
    }
}

/// Up to five rows of the table, spread from its first to its last.
fn spread(all: &[Vec<Cell>]) -> Vec<&Vec<Cell>> {
    let last = all.len().saturating_sub(1);
    let mut places: Vec<usize> = vec![0, last / 4, last / 2, last.saturating_sub(last / 4), last];
    places.sort_unstable();
    places.dedup();
    places.into_iter().filter_map(|place| all.get(place)).collect()
}

fn ids_of(cells: &[Cell]) -> Vec<Uuid> {
    cells.iter().filter_map(|cell| if let Cell::Id(id) = cell { Some(*id) } else { None }).collect()
}

/// Every attack on the table of `S`: each column of the first and the last row changed, each row removed, each column of the
/// first and the last row changed in a copy that is added.
async fn sweep<S: store::stored::Reads>(scene: &Scene, table: impl Iden + Clone + 'static, label: &str) -> Result<Tally, String>
where
    Refusal: From<S::Refusal>,
{
    let attacker = Attacker::connect(&scene.lane.url).await?;
    let held: Vec<S> = rows(&scene.lane.walls, &scene.writer, table).await?;
    let all: Vec<Vec<Cell>> = held.iter().map(|row| row.cells().map_err(shown)).collect::<Result<_, _>>()?;
    let ends = spread(&all);
    let names: Vec<String> = S::columns().iter().map(Iden::to_string).collect();
    let mut tally = Tally { defended: 0, named: 0, faults: Vec::new(), errored: Vec::new() };
    for cells in &ends {
        let expected = scene.commits_of(&ids_of(cells));
        let donor = attacker.tag_of::<S>(cells).await?;
        for (at, name) in names.iter().enumerate() {
            let old = cells.get(at).ok_or_else(|| String::from("a cell short of its columns"))?;
            let new = altered(old)?;
            // A column changed in place.
            let landed = attacker.set::<S>(cells, at, &new).await?;
            if landed == Landed::Accepted {
                let judged = judge(scene, &expected, &ids_of(cells)).await?;
                let mut now = (*cells).clone();
                *now.get_mut(at).ok_or_else(|| String::from("a cell short of its columns"))? = new.clone();
                let back = attacker.set::<S>(&now, at, old).await?;
                if back != Landed::Accepted {
                    return Err(format!("{label}: the attack could not be undone: {back:?}"));
                }
                tally.record(judged, &format!("{label}.{name} changed in a row of commits {expected:?}"));
            } else {
                tally.defended = tally.defended.saturating_add(1);
            }
            // A copy of the row with the column changed, added. A copy under another wall is no row of this wall.
            if name == "wall" {
                continue;
            }
            let mut copy = (*cells).clone();
            *copy.get_mut(at).ok_or_else(|| String::from("a cell short of its columns"))? = new;
            let landed = attacker.insert::<S>(&copy, &donor).await?;
            if landed == Landed::Accepted {
                let judged = judge(scene, &expected, &ids_of(&copy)).await?;
                let undone = attacker.remove::<S>(&copy).await?;
                if undone != Landed::Accepted {
                    return Err(format!("{label}: the added row could not be removed: {undone:?}"));
                }
                tally.record(judged, &format!("{label}.{name} changed in a copy added beside a row of commits {expected:?}"));
            } else {
                tally.defended = tally.defended.saturating_add(1);
            }
        }
    }
    // Each row removed.
    for cells in &all {
        let expected = scene.commits_of(&ids_of(cells));
        let own = attacker.tag_of::<S>(cells).await?;
        let landed = attacker.remove::<S>(cells).await?;
        if landed == Landed::Accepted {
            let judged = judge(scene, &expected, &ids_of(cells)).await?;
            let back = attacker.insert::<S>(cells, &own).await?;
            if back != Landed::Accepted {
                return Err(format!("{label}: the removed row could not be put back: {back:?}"));
            }
            tally.record(judged, &format!("{label} row of commits {expected:?} removed"));
        } else {
            tally.defended = tally.defended.saturating_add(1);
        }
    }
    let after = scene.verify().await?;
    if after.findings().is_empty() { Ok(tally) } else { Err(format!("{label}: the wall is not whole after the attacks were undone: {:?}", after.findings())) }
}

/// A test of one table: the scene built, the table swept, its faults listed.
macro_rules! door {
    ($named:ident, $readable:ident, $row:ty, $table:expr, $label:literal) => {
        #[test]
        fn $named() -> Result<(), String> {
            run(async {
                let scene = built().await?;
                sweep::<$row>(&scene, $table, $label).await?.verdict($label)
            })
        }

        #[test]
        fn $readable() -> Result<(), String> {
            run(async {
                let scene = built().await?;
                sweep::<$row>(&scene, $table, $label).await?.verdict_unreadable($label)
            })
        }
    };
}

door!(immutable_rows_around_the_engine_in_units_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_units_is_a_finding_and_not_an_error, Start<base::mark::Read>, StartColumn::Table, "units");
door!(immutable_rows_around_the_engine_in_unit_versions_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_unit_versions_is_a_finding_and_not_an_error, VersionRow<base::mark::Read>, VersionColumn::Table, "unit_versions");
door!(immutable_rows_around_the_engine_in_facts_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_facts_is_a_finding_and_not_an_error, FactRow<base::mark::Read>, FactColumn::Table, "facts");
door!(immutable_rows_around_the_engine_in_holdings_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_holdings_is_a_finding_and_not_an_error, HoldingRow<base::mark::Read>, HoldingColumn::Table, "holdings");
door!(immutable_rows_around_the_engine_in_triggers_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_triggers_is_a_finding_and_not_an_error, TriggerRow<base::mark::Read>, TriggerColumn::Table, "triggers");
door!(immutable_rows_around_the_engine_in_trigger_facts_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_trigger_facts_is_a_finding_and_not_an_error, TriggerFactRow<base::mark::Read>, TriggerFactColumn::Table, "trigger_facts");
door!(immutable_rows_around_the_engine_in_transactions_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_transactions_is_a_finding_and_not_an_error, Header<engine::cause::Cause, base::mark::Read>, TransactionColumn::Table, "transactions");
door!(immutable_rows_around_the_engine_in_paths_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_paths_is_a_finding_and_not_an_error, PathRow<base::mark::Read>, PathColumn::Table, "paths");
door!(immutable_rows_around_the_engine_in_transaction_facts_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_transaction_facts_is_a_finding_and_not_an_error, TransactionFactRow<base::mark::Read>, TransactionFactColumn::Table, "transaction_facts");
door!(immutable_rows_around_the_engine_in_nodes_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_nodes_is_a_finding_and_not_an_error, NodeHeader<base::mark::Read>, NodeColumn::Table, "nodes");
door!(immutable_rows_around_the_engine_in_node_versions_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_node_versions_is_a_finding_and_not_an_error, NodeVersionRow<base::mark::Read>, NodeVersionColumn::Table, "node_versions");
door!(immutable_rows_around_the_engine_in_node_facts_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_node_facts_is_a_finding_and_not_an_error, NodeFactRow<base::mark::Read>, NodeFactColumn::Table, "node_facts");
door!(immutable_rows_around_the_engine_in_node_current_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_node_current_is_a_finding_and_not_an_error, NodeCurrent<base::mark::Read>, CurrentColumn::Table, "node_current");
door!(immutable_rows_around_the_engine_in_memberships_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_memberships_is_a_finding_and_not_an_error, Change<base::mark::Read>, MembershipColumn::Table, "memberships");
door!(immutable_rows_around_the_engine_in_actions_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_actions_is_a_finding_and_not_an_error, ActionRow<base::mark::Read>, ActionColumn::Table, "actions");
door!(immutable_rows_around_the_engine_in_action_facts_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_action_facts_is_a_finding_and_not_an_error, ActionFactRow<base::mark::Read>, ActionFactColumn::Table, "action_facts");
door!(immutable_rows_around_the_engine_in_seal_blocks_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_seal_blocks_is_a_finding_and_not_an_error, BlockRow<base::mark::Read>, BlockColumn::Table, "seal_blocks");
door!(immutable_rows_around_the_engine_in_fact_declarations_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_fact_declarations_is_a_finding_and_not_an_error, FactDeclarationRow<base::mark::Read>, FactDeclarationColumn::Table, "fact_declarations");
door!(immutable_rows_around_the_engine_in_fact_declaration_ends_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_fact_declaration_ends_is_a_finding_and_not_an_error, FactEndRow<base::mark::Read>, Ends::Fact, "fact_declaration_ends");
door!(immutable_rows_around_the_engine_in_measures_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_measures_is_a_finding_and_not_an_error, MeasureRow<base::mark::Read>, MeasureColumn::Table, "measures");
door!(immutable_rows_around_the_engine_in_measure_ends_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_measure_ends_is_a_finding_and_not_an_error, MeasureEndRow<base::mark::Read>, Ends::Measure, "measure_ends");
door!(immutable_rows_around_the_engine_in_commands_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_commands_is_a_finding_and_not_an_error, CommandRow<base::mark::Read>, CommandColumn::Table, "commands");
door!(immutable_rows_around_the_engine_in_grant_nodes_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_grant_nodes_is_a_finding_and_not_an_error, GrantRow<base::mark::Read>, GrantColumn::Table, "grant_nodes");
door!(immutable_rows_around_the_engine_in_act_nodes_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_act_nodes_is_a_finding_and_not_an_error, ActNodeRow<engine::cause::Cause, base::mark::Read>, ActNodeColumn::Table, "act_nodes");
door!(immutable_rows_around_the_engine_in_origin_keys_are_named_by_the_seal, audited_a_row_a_unit_cannot_read_in_origin_keys_is_a_finding_and_not_an_error, KeyRow<base::mark::Read>, KeyColumn::Table, "origin_keys");

/// The store gives rows in no defined order: every version row of the commit that made the most versions is taken out and put
/// back, each with its own tag, in the reverse order, so the store gives them in another order. Nothing in them changed, so
/// the seal must name nothing: the verifier reads a commit's versions back in the order it sealed them, never the store's.
#[test]
fn deterministic_a_commits_versions_put_back_in_another_order_leave_the_wall_whole() -> Result<(), String> {
    run(async {
        let scene = built().await?;
        let attacker = Attacker::connect(&scene.lane.url).await?;
        let held: Vec<VersionRow<base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, VersionColumn::Table).await?;
        let most = held
            .iter()
            .map(|row| held.iter().filter(|other| other.tx() == row.tx()).collect::<Vec<&VersionRow<base::mark::Read>>>())
            .max_by_key(Vec::len)
            .ok_or_else(|| String::from("the scene made no version"))?;
        if most.len() < 2 {
            return Err(format!("the scene's largest commit made {} version, two or more are needed", most.len()));
        }
        let mut taken = Vec::new();
        for row in most {
            let cells = row.cells().map_err(shown)?;
            let tag = attacker.tag_of::<VersionRow>(&cells).await?;
            if attacker.remove::<VersionRow>(&cells).await? != Landed::Accepted {
                return Err(String::from("a version row could not be taken out"));
            }
            taken.push((cells, tag));
        }
        for (cells, tag) in taken.iter().rev() {
            if attacker.insert::<VersionRow>(cells, tag).await? != Landed::Accepted {
                return Err(String::from("a version row could not be put back"));
            }
        }
        let after = scene.verify().await?;
        if after.findings().is_empty() { Ok(()) } else { Err(format!("versions put back in another order were named: {:?}", after.findings())) }
    })
}

// ---- door 1, the second half: the schema itself taken apart ----

/// The attacks of `sweep`, and an exact copy of each of up to five rows added, on a wall whose database has lost every key,
/// reference and check: the database refuses nothing, so the seal is the only defense. A copy is made on a wall of its own
/// each time, since two identical rows cannot be told apart to be removed again.
async fn bare<S: store::stored::Reads>(table: impl Iden + Clone + 'static, label: &str) -> Result<Tally, String>
where
    Refusal: From<S::Refusal>,
{
    let scene = built().await?;
    if Attacker::connect(&scene.lane.url).await?.drop_every_constraint().await? == 0 {
        return Err(format!("{label}: the schema holds no constraint to drop"));
    }
    let mut tally = sweep::<S>(&scene, table.clone(), label).await?;
    let count = rows::<S>(&scene.lane.walls, &scene.writer, table.clone()).await?.len();
    let last = count.saturating_sub(1);
    let mut places: Vec<usize> = vec![0, last / 4, last / 2, last.saturating_sub(last / 4), last];
    places.sort_unstable();
    places.dedup();
    for place in places {
        let fresh = built().await?;
        let attacker = Attacker::connect(&fresh.lane.url).await?;
        let _dropped = attacker.drop_every_constraint().await?;
        let held: Vec<S> = rows(&fresh.lane.walls, &fresh.writer, table.clone()).await?;
        let cells = held.get(place).ok_or_else(|| String::from("a row short of the table"))?.cells().map_err(shown)?;
        let expected = fresh.commits_of(&ids_of(&cells));
        let tag = attacker.tag_of::<S>(&cells).await?;
        let landed = attacker.insert::<S>(&cells, &tag).await?;
        if landed == Landed::Accepted {
            let judged = judge(&fresh, &expected, &ids_of(&cells)).await?;
            tally.record(judged, &format!("{label} row of commits {expected:?} added again, exactly as it is"));
        } else {
            tally.defended = tally.defended.saturating_add(1);
        }
    }
    Ok(tally)
}

/// A test of one table on a wall with no key left.
macro_rules! bare_door {
    ($named:ident, $row:ty, $table:expr, $label:literal) => {
        #[test]
        fn $named() -> Result<(), String> {
            run(async {
                let tally = bare::<$row>($table, $label).await?;
                tally.verdict($label)
            })
        }
    };
}

bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_units_are_named_by_the_seal, Start<base::mark::Read>, StartColumn::Table, "units");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_unit_versions_are_named_by_the_seal, VersionRow<base::mark::Read>, VersionColumn::Table, "unit_versions");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_facts_are_named_by_the_seal, FactRow<base::mark::Read>, FactColumn::Table, "facts");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_holdings_are_named_by_the_seal, HoldingRow<base::mark::Read>, HoldingColumn::Table, "holdings");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_triggers_are_named_by_the_seal, TriggerRow<base::mark::Read>, TriggerColumn::Table, "triggers");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_trigger_facts_are_named_by_the_seal, TriggerFactRow<base::mark::Read>, TriggerFactColumn::Table, "trigger_facts");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_transactions_are_named_by_the_seal, Header<engine::cause::Cause, base::mark::Read>, TransactionColumn::Table, "transactions");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_paths_are_named_by_the_seal, PathRow<base::mark::Read>, PathColumn::Table, "paths");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_transaction_facts_are_named_by_the_seal, TransactionFactRow<base::mark::Read>, TransactionFactColumn::Table, "transaction_facts");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_nodes_are_named_by_the_seal, NodeHeader<base::mark::Read>, NodeColumn::Table, "nodes");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_node_versions_are_named_by_the_seal, NodeVersionRow<base::mark::Read>, NodeVersionColumn::Table, "node_versions");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_node_facts_are_named_by_the_seal, NodeFactRow<base::mark::Read>, NodeFactColumn::Table, "node_facts");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_node_current_are_named_by_the_seal, NodeCurrent<base::mark::Read>, CurrentColumn::Table, "node_current");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_memberships_are_named_by_the_seal, Change<base::mark::Read>, MembershipColumn::Table, "memberships");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_actions_are_named_by_the_seal, ActionRow<base::mark::Read>, ActionColumn::Table, "actions");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_action_facts_are_named_by_the_seal, ActionFactRow<base::mark::Read>, ActionFactColumn::Table, "action_facts");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_seal_blocks_are_named_by_the_seal, BlockRow<base::mark::Read>, BlockColumn::Table, "seal_blocks");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_fact_declarations_are_named_by_the_seal, FactDeclarationRow<base::mark::Read>, FactDeclarationColumn::Table, "fact_declarations");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_fact_declaration_ends_are_named_by_the_seal, FactEndRow<base::mark::Read>, Ends::Fact, "fact_declaration_ends");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_measures_are_named_by_the_seal, MeasureRow<base::mark::Read>, MeasureColumn::Table, "measures");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_measure_ends_are_named_by_the_seal, MeasureEndRow<base::mark::Read>, Ends::Measure, "measure_ends");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_commands_are_named_by_the_seal, CommandRow<base::mark::Read>, CommandColumn::Table, "commands");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_grant_nodes_are_named_by_the_seal, GrantRow<base::mark::Read>, GrantColumn::Table, "grant_nodes");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_act_nodes_are_named_by_the_seal, ActNodeRow<engine::cause::Cause, base::mark::Read>, ActNodeColumn::Table, "act_nodes");
bare_door!(immutable_with_every_key_dropped_rows_around_the_engine_in_origin_keys_are_named_by_the_seal, KeyRow<base::mark::Read>, KeyColumn::Table, "origin_keys");
