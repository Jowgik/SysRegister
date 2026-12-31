//! Ban 17, no wrapper (docs/ban.md), as a workspace test. Two checks:
//!
//! 1. `ban_17_no_wrapper_stands_in_any_crate` runs the check over `crates/*/src` of this workspace. It is RED while a
//!    wrapper stands: the report lists every site as `file:line`. It is not ignored; it goes green only when the wrappers
//!    are removed (docs/ban.md, ban 17).
//! 2. `control_*` run the same check over the fixtures under `tests/ban/fixtures`: each planted wrapper must be caught at its
//!    line, and each allowed shape must pass. A check that finds nothing in the crates is proven only by these.
//!
//! Ban 18, no type alias (docs/ban.md): `ban_18_no_type_alias_stands_in_the_workspace` runs the alias check over every
//! `.rs` file under `crates/` and `tests/`, test code included; `control_every_planted_alias_is_caught_at_its_line` holds it
//! to the planted aliases of `tests/ban/fixtures/aliases`, and to the associated types beside them, which it must pass.
//!
//! Ban 19, no stored list and no finder (docs/ban.md): `ban_19_no_stored_list_or_finder_in_the_atoms` runs the check over the
//! src of the atom crates (base, record, trigger, node, transaction, action) and, by the founder's 2026-11-23 "yes.", over
//! every engine crate's source (engine, unit, store, operators, seal, sealer, contract, front, portal), macro bodies included;
//! `control_every_planted_list_and_finder_is_caught_at_its_line` holds it to `tests/ban/fixtures/lists`, whose allowed shapes
//! beside the planted ones it must pass.
//!
//! Zero-cost abstractions (docs/design/rust-properties.md): `zero_cost_abstractions_no_dyn_box_rc_arc_or_leak_in_the_atoms`
//! searches the src of the six atom crates as plain text, outside comments;
//! `control_every_planted_indirection_is_caught_at_its_line` holds it to `tests/ban/fixtures/zero-cost`, whose allowed shapes
//! beside the planted ones it must pass.
//!
//! Cite by topic (docs/founder-rulings.md, its duty line): `no_line_cite_of_the_rulings_stands_in_the_workspace` searches
//! `crates`, `tests`, `tools`, `scripts` and `docs` as plain text for the rulings' file name followed by `:` and a digit;
//! `control_every_planted_line_cite_is_caught_at_its_line` holds it to `tests/ban/fixtures/line-cites`, whose cites by topic
//! beside the planted ones it must pass.
//!
//! Ban 20, no text failure (docs/founder-rulings.md, 2026-12-23): `ban_20_no_function_returns_a_text_failure_in_the_workspace` runs
//! the check over every `.rs` file of every member crate, test code and macro bodies included, with no file and no function left out;
//! `control_every_planted_text_failure_is_caught_at_its_line` holds it to `tests/ban/fixtures/loose`, whose allowed shapes beside the
//! planted ones it must pass.
//!
//! Ban 21, no dropped failure (docs/founder-rulings.md, 2026-12-23): `ban_21_no_failure_is_dropped_in_the_workspace` refuses every
//! `if let Ok(..)` with no `else` and every `while let Ok(..)` in every `.rs` file of every member crate, test code and macro bodies
//! included; `control_every_planted_dropped_failure_is_caught_at_its_line` holds it to `tests/ban/fixtures/dropped`, whose allowed
//! shapes beside the planted ones it must pass.
//!
//! No assert macro (clippy.toml): each check returns `Result<(), Failure>`, and the harness fails the test on `Err`.

use std::path::{Path, PathBuf};

use support::failure::Failure;
use ban::{Shape, Site, aliases_in_dir, aliases_in_workspace, lists_in_atoms, lists_in_dir, lists_in_engine, sites_in_dir, sites_in_workspace};
use ban::{Code, codes_in_source, codes_in_workspace};
use ban::{indirections_in_atoms, indirections_in_dir};
use ban::{line_cites_in_dir, line_cites_in_workspace};
use ban::dropped::{dropped_failures_in_dir, dropped_failures_in_workspace};
use ban::loose::{text_failures_in_dir, text_failures_in_workspace};

#[test]
fn ban_19_no_stored_list_or_finder_in_the_atoms() -> Result<(), Failure> {
    let mut sites = lists_in_atoms(&root())?;
    sites.extend(lists_in_engine(&root())?);
    if sites.is_empty() {
        return Ok(());
    }
    Err(Failure::standing("ban 19 (docs/ban.md): stored lists and finders in the engine crates' src", &sites))
}

#[test]
fn zero_cost_abstractions_no_dyn_box_rc_arc_or_leak_in_the_atoms() -> Result<(), Failure> {
    let sites = ban::without_required_boxes(indirections_in_atoms(&root())?);
    if sites.is_empty() {
        return Ok(());
    }
    Err(Failure::standing("zero-cost abstractions (docs/design/rust-properties.md): indirections in the atom crates' src", &sites))
}

#[test]
fn control_every_planted_indirection_is_caught_at_its_line() -> Result<(), Failure> {
    let found = indirections_in_dir(&fixtures().join("zero-cost"), &fixtures())?;
    let file = "zero-cost/planted.rs";
    let want = vec![
        planted(file, 2, "dyn", Shape::Indirection),
        planted(file, 3, "Box<", Shape::Indirection),
        planted(file, 4, "Box::", Shape::Indirection),
        planted(file, 5, "Rc<", Shape::Indirection),
        planted(file, 6, "Arc<", Shape::Indirection),
        planted(file, 7, "Rc::", Shape::Indirection),
        planted(file, 8, "Arc::", Shape::Indirection),
        planted(file, 9, ".leak(", Shape::Indirection),
        planted(file, 10, "Box<", Shape::Indirection),
        planted(file, 16, "dyn", Shape::Indirection),
    ];
    if found == want {
        return Ok(());
    }
    Err(Failure::unequal("the planted indirections, caught exactly (comments and near names beside them must pass)", &want, &found))
}

/// The files that read a stored row back and find a row's key: no cell and no key is found by a search there (the class of
/// `Cell::named` and `Covered::key`, founder-rulings.md#no-sql-and-strict-code).
const ROW_READERS: [&str; 136] = [
    "crates/engine/src/sealing/atoms.rs",
    "crates/engine/src/sealing/audit.rs",
    "crates/engine/src/sealing/audit/declaring.rs",
    "crates/engine/src/sealing/audit/last_of.rs",
    "crates/engine/src/sealing/audit/stored_chain.rs",
    "crates/engine/src/sealing/audit/verification.rs",
    "crates/engine/src/sealing/batch.rs",
    "crates/engine/src/sealing/batch/cover.rs",
    "crates/engine/src/sealing/batch/reach_of.rs",
    "crates/engine/src/sealing/batch/seal.rs",
    "crates/engine/src/sealing/batch/wrote.rs",
    "crates/engine/src/sealing/batched.rs",
    "crates/engine/src/sealing/block.rs",
    "crates/engine/src/sealing/block_names.rs",
    "crates/engine/src/sealing/block_repeat.rs",
    "crates/engine/src/sealing/blocks.rs",
    "crates/engine/src/sealing/blocks_load.rs",
    "crates/engine/src/sealing/changes.rs",
    "crates/engine/src/sealing/changes_apply.rs",
    "crates/engine/src/sealing/changes_of.rs",
    "crates/engine/src/sealing/commit.rs",
    "crates/engine/src/sealing/cover.rs",
    "crates/engine/src/sealing/covered.rs",
    "crates/engine/src/sealing/covering.rs",
    "crates/engine/src/sealing/defines.rs",
    "crates/engine/src/sealing/derived.rs",
    "crates/engine/src/sealing/grouped.rs",
    "crates/engine/src/sealing/hangs.rs",
    "crates/engine/src/sealing/held.rs",
    "crates/engine/src/sealing/held/audited.rs",
    "crates/engine/src/sealing/held/auditing.rs",
    "crates/engine/src/sealing/held/block_act.rs",
    "crates/engine/src/sealing/held/command_touches.rs",
    "crates/engine/src/sealing/held/commanded.rs",
    "crates/engine/src/sealing/held/failing.rs",
    "crates/engine/src/sealing/held/failing_acts.rs",
    "crates/engine/src/sealing/held/finding_act.rs",
    "crates/engine/src/sealing/held/found.rs",
    "crates/engine/src/sealing/held/held_unit.rs",
    "crates/engine/src/sealing/held/hold.rs",
    "crates/engine/src/sealing/held/latest.rs",
    "crates/engine/src/sealing/held/rebuilt_holdings.rs",
    "crates/engine/src/sealing/held/repeat_touches.rs",
    "crates/engine/src/sealing/held/scan.rs",
    "crates/engine/src/sealing/held/tags.rs",
    "crates/engine/src/sealing/held/telling.rs",
    "crates/engine/src/sealing/held/told.rs",
    "crates/engine/src/sealing/held/units_of.rs",
    "crates/engine/src/sealing/held/why.rs",
    "crates/engine/src/sealing/holding_check.rs",
    "crates/engine/src/sealing/holdings.rs",
    "crates/engine/src/sealing/holdings_agree.rs",
    "crates/engine/src/sealing/hung_keys.rs",
    "crates/engine/src/sealing/hung_rows.rs",
    "crates/engine/src/sealing/hung_tables.rs",
    "crates/engine/src/sealing/load.rs",
    "crates/engine/src/sealing/lost.rs",
    "crates/engine/src/sealing/observation.rs",
    "crates/engine/src/sealing/observed.rs",
    "crates/engine/src/sealing/ordered.rs",
    "crates/engine/src/sealing/orphans.rs",
    "crates/engine/src/sealing/putting.rs",
    "crates/engine/src/sealing/reach.rs",
    "crates/engine/src/sealing/reach_rows.rs",
    "crates/engine/src/sealing/reached.rs",
    "crates/engine/src/sealing/recomputed.rs",
    "crates/engine/src/sealing/recomputes.rs",
    "crates/engine/src/sealing/refused.rs",
    "crates/engine/src/sealing/repeats_unsealed.rs",
    "crates/engine/src/sealing/resume.rs",
    "crates/engine/src/sealing/root_paths.rs",
    "crates/engine/src/sealing/rows.rs",
    "crates/engine/src/sealing/runs.rs",
    "crates/engine/src/sealing/sealed.rs",
    "crates/engine/src/sealing/select.rs",
    "crates/engine/src/sealing/settle.rs",
    "crates/engine/src/sealing/stored_blocks.rs",
    "crates/engine/src/sealing/tell.rs",
    "crates/engine/src/sealing/verify.rs",
    "crates/engine/src/sealing/versions.rs",
    "crates/engine/src/sealing/walked.rs",
    "crates/store/src/stored.rs",
    "crates/store/src/stored/cell.rs",
    "crates/store/src/stored/cell_bound.rs",
    "crates/store/src/stored/cell_read_back.rs",
    "crates/store/src/stored/cell_reading.rs",
    "crates/store/src/stored/cells.rs",
    "crates/store/src/stored/checks.rs",
    "crates/store/src/stored/cover.rs",
    "crates/store/src/stored/insert.rs",
    "crates/store/src/stored/insert_building.rs",
    "crates/store/src/stored/keep.rs",
    "crates/store/src/stored/kind.rs",
    "crates/store/src/stored/kind_column.rs",
    "crates/store/src/stored/lends.rs",
    "crates/store/src/stored/reach.rs",
    "crates/store/src/stored/reaches.rs",
    "crates/store/src/stored/reads.rs",
    "crates/store/src/stored/row.rs",
    "crates/store/src/stored/row_column.rs",
    "crates/store/src/stored/row_reading.rs",
    "crates/store/src/stored/sealing.rs",
    "crates/store/src/stored/shared.rs",
    "crates/store/src/stored/sink.rs",
    "crates/store/src/stored/sink_inserts.rs",
    "crates/store/src/stored/stored_row.rs",
    "crates/store/src/stored/tag_column.rs",
    "crates/store/src/stored/tag_leaf.rs",
    "crates/engine/src/store.rs",
    "crates/engine/src/store/around.rs",
    "crates/engine/src/store/begin.rs",
    "crates/engine/src/store/bound.rs",
    "crates/engine/src/store/cell_read_back.rs",
    "crates/engine/src/store/cell_sent.rs",
    "crates/engine/src/store/cells.rs",
    "crates/engine/src/store/checked_read.rs",
    "crates/engine/src/store/clock.rs",
    "crates/engine/src/store/ending.rs",
    "crates/engine/src/store/failing_tags.rs",
    "crates/engine/src/store/inserting.rs",
    "crates/engine/src/store/login.rs",
    "crates/engine/src/store/now.rs",
    "crates/engine/src/store/one_wall.rs",
    "crates/engine/src/store/prepared.rs",
    "crates/engine/src/store/preparing.rs",
    "crates/engine/src/store/reading_columns.rs",
    "crates/engine/src/store/row_insert.rs",
    "crates/engine/src/store/selected.rs",
    "crates/engine/src/store/table_name.rs",
    "crates/engine/src/store/tag_check.rs",
    "crates/engine/src/store/tagged.rs",
    "crates/engine/src/store/tagging.rs",
    "crates/engine/src/store/unchecked_read.rs",
    "crates/engine/src/store/unread.rs",
    "crates/engine/src/store/whole_table.rs",
    "crates/engine/src/store/work.rs",
];

#[test]
fn no_finder_reads_a_stored_row_or_its_key() -> Result<(), Failure> {
    let mut sites = Vec::new();
    for file in ROW_READERS {
        let source = std::fs::read_to_string(root().join(file)).map_err(|why| Failure::file(Path::new(file), why))?;
        sites.extend(ban::lists_in_source(file, &source)?.into_iter().filter(|site| site.shape == Shape::Finder));
    }
    if sites.is_empty() {
        return Ok(());
    }
    Err(Failure::standing("searches that find a stored row's cell or key", &sites))
}

#[test]
fn control_every_planted_list_and_finder_is_caught_at_its_line() -> Result<(), Failure> {
    let found = lists_in_dir(&fixtures().join("lists"), &fixtures())?;
    let file = "lists/planted.rs";
    let want = vec![
        planted(file, 2, "CASES", Shape::StoredList),
        planted(file, 3, "NAMES", Shape::StoredList),
        planted(file, 4, "LOCAL", Shape::StoredList),
        planted(file, 5, "COUNTS", Shape::StoredList),
        planted(file, 8, "ALL", Shape::StoredList),
        planted(file, 12, "find", Shape::Finder),
        planted(file, 13, "position", Shape::Finder),
        planted(file, 14, "rposition", Shape::Finder),
        planted(file, 15, "find_map", Shape::Finder),
    ];
    if found == want {
        return Ok(());
    }
    Err(Failure::unequal("the planted lists and finders, caught exactly (the allowed shapes beside them must pass)", &want, &found))
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

#[test]
fn ban_17_no_wrapper_stands_in_any_crate() -> Result<(), Failure> {
    let sites = sites_in_workspace(&root())?;
    if sites.is_empty() {
        return Ok(());
    }
    Err(Failure::standing("ban 17 (docs/ban.md): wrappers in crates/*/src, each a type that wraps a single value", &sites))
}

fn planted(file: &str, line: usize, name: &str, shape: Shape) -> Site {
    Site { file: file.to_string(), line, name: name.to_string(), shape }
}

#[test]
fn control_every_planted_wrapper_is_caught_at_its_line() -> Result<(), Failure> {
    let dir = fixtures().join("planted");
    let found = sites_in_dir(&dir, &fixtures())?;
    let file = "planted/wrappers.rs";
    let want = vec![
        planted(file, 4, "TupleWrapper", Shape::TupleStruct),
        planted(file, 6, "NamedWrapper", Shape::NamedStruct),
        planted(file, 10, "EnumTupleWrapper::Only", Shape::EnumOneVariant),
        planted(file, 14, "EnumNamedWrapper::Only", Shape::EnumOneVariant),
        planted(file, 19, "InsideAModule", Shape::TupleStruct),
        planted(file, 23, "InsideAFunction", Shape::TupleStruct),
        planted(file, 26, "GenericWrapper", Shape::TupleStruct),
        planted(file, 28, "PrivateWrapper", Shape::TupleStruct),
        planted(file, 32, "NotTestCode", Shape::TupleStruct),
    ];
    if found == want {
        return Ok(());
    }
    Err(Failure::unequal("the planted wrappers, caught exactly", &want, &found))
}

#[test]
fn control_every_allowed_shape_passes() -> Result<(), Failure> {
    let dir = fixtures().join("allowed");
    let found = sites_in_dir(&dir, &fixtures())?;
    if found.is_empty() {
        return Ok(());
    }
    Err(Failure::standing("allowed shapes caught as wrappers", &found))
}

#[test]
fn ban_18_no_type_alias_stands_in_the_workspace() -> Result<(), Failure> {
    let sites = aliases_in_workspace(&root())?;
    if sites.is_empty() {
        return Ok(());
    }
    Err(Failure::standing("ban 18 (docs/ban.md): type aliases in crates/ or tests/, each a second name of a type", &sites))
}

#[test]
fn ban_20_no_function_returns_a_text_failure_in_the_workspace() -> Result<(), Failure> {
    let sites = text_failures_in_workspace(&root())?;
    if sites.is_empty() {
        return Ok(());
    }
    Err(Failure::standing("ban 20 (docs/founder-rulings.md, 2026-12-23): functions of the workspace whose failure no type names", &sites))
}

#[test]
fn control_every_planted_text_failure_is_caught_at_its_line() -> Result<(), Failure> {
    let found = text_failures_in_dir(&fixtures().join("loose"), &fixtures())?;
    let file = "loose/planted.rs";
    let want = vec![
        planted(file, 2, "plain", Shape::TextFailure),
        planted(file, 3, "of_a_value", Shape::TextFailure),
        planted(file, 4, "by_its_core_path", Shape::TextFailure),
        planted(file, 5, "awaited", Shape::TextFailure),
        planted(file, 6, "a_future", Shape::TextFailure),
        planted(file, 9, "method", Shape::TextFailure),
        planted(file, 12, "required", Shape::TextFailure),
        planted(file, 16, "in_test_code", Shape::TextFailure),
        planted(file, 20, "name", Shape::TextFailure),
        planted(file, 21, "within_a_macro_call", Shape::TextFailure),
    ];
    if found == want {
        return Ok(());
    }
    Err(Failure::unequal("the planted text failures, caught exactly (a typed failure and a text that is no failure must pass)", &want, &found))
}

#[test]
fn ban_21_no_failure_is_dropped_in_the_workspace() -> Result<(), Failure> {
    let sites = dropped_failures_in_workspace(&root())?;
    if sites.is_empty() {
        return Ok(());
    }
    Err(Failure::standing("ban 21 (docs/founder-rulings.md, 2026-12-23): sites of the workspace that take an Ok and drop the Err unseen", &sites))
}

#[test]
fn control_every_planted_dropped_failure_is_caught_at_its_line() -> Result<(), Failure> {
    let found = dropped_failures_in_dir(&fixtures().join("dropped"), &fixtures())?;
    let file = "dropped/planted.rs";
    let want = vec![
        planted(file, 3, "if let Ok", Shape::DroppedFailure),
        planted(file, 4, "if let Ok", Shape::DroppedFailure),
        planted(file, 5, "if let Ok", Shape::DroppedFailure),
        planted(file, 6, "if let Ok", Shape::DroppedFailure),
        planted(file, 7, "while let Ok", Shape::DroppedFailure),
        planted(file, 8, "if let Ok", Shape::DroppedFailure),
        planted(file, 9, "if let Ok", Shape::DroppedFailure),
        planted(file, 10, "while let Ok", Shape::DroppedFailure),
        planted(file, 13, "if let Ok", Shape::DroppedFailure),
    ];
    if found == want {
        return Ok(());
    }
    Err(Failure::unequal("the planted dropped failures, caught exactly (a condition with an else, a let else and a match must pass)", &want, &found))
}

#[test]
fn a_refusal_code_is_given_once_in_the_workspace() -> Result<(), Failure> {
    let repeated = repeated_in(&codes_in_workspace(&root())?);
    if repeated.is_empty() {
        return Ok(());
    }
    Err(Failure::standing("codes that name more than one refusal (a code is given once and never reused, crates/base/src/lib.rs)", &repeated))
}

/// Each code that more than one refusal carries, with the table and variant of each, in code order.
fn repeated_in(codes: &[Code]) -> Vec<String> {
    let mut sorted: Vec<&Code> = codes.iter().collect();
    sorted.sort_by(|left, right| left.code.cmp(&right.code));
    let mut repeated = Vec::new();
    let mut group: Vec<&Code> = Vec::new();
    for held in sorted {
        let same = group.first().is_some_and(|first| first.code == held.code);
        if !same && !group.is_empty() {
            push_repeated(&group, &mut repeated);
            group.clear();
        }
        group.push(held);
    }
    push_repeated(&group, &mut repeated);
    repeated
}

fn push_repeated(group: &[&Code], repeated: &mut Vec<String>) {
    let Some(first) = group.first() else {
        return;
    };
    if group.len() < 2 {
        return;
    }
    let sites: Vec<String> = group.iter().map(|held| format!("{}::{} ({})", held.table, held.variant, held.code)).collect();
    repeated.push(format!("{} is given {} times: {}", first.code, group.len(), sites.join(", ")));
}

#[test]
fn control_a_planted_repeated_code_is_caught() -> Result<(), Failure> {
    let path = fixtures().join("codes").join("planted.rs");
    let source = std::fs::read_to_string(&path).map_err(|why| Failure::file(&path, why))?;
    let found = codes_in_source("codes/planted.rs", &source)?;
    let want = vec![String::from("JG1 is given 2 times: Planted::First (JG1), Planted::Second (JG1)")];
    let repeated = repeated_in(&found);
    if repeated == want {
        return Ok(());
    }
    Err(Failure::unequal("the planted repeated code, caught exactly (a code given once beside it must pass)", &want, &repeated))
}

#[test]
fn control_every_planted_alias_is_caught_at_its_line() -> Result<(), Failure> {
    let dir = fixtures().join("aliases");
    let found = aliases_in_dir(&dir, &fixtures(), &[])?;
    let file = "aliases/planted.rs";
    let want = vec![
        planted(file, 2, "Plain", Shape::Alias),
        planted(file, 3, "Public", Shape::Alias),
        planted(file, 4, "Crate", Shape::Alias),
        planted(file, 6, "InsideAModule", Shape::Alias),
        planted(file, 9, "InsideAFunction", Shape::Alias),
        planted(file, 13, "InTestCode", Shape::Alias),
    ];
    if found == want {
        return Ok(());
    }
    Err(Failure::unequal("the planted aliases, caught exactly (an associated type is no alias)", &want, &found))
}

#[test]
fn no_line_cite_of_the_rulings_stands_in_the_workspace() -> Result<(), Failure> {
    let sites = line_cites_in_workspace(&root())?;
    if sites.is_empty() {
        return Ok(());
    }
    Err(Failure::standing("cites by line number (docs/founder-rulings.md: cite by topic, each naming the `## topic` that holds the ruling)", &sites))
}

#[test]
fn no_accept_stands_outside_the_one_listen_owner() -> Result<(), Failure> {
    let sites = ban::accepts_in_workspace(&root())?;
    if sites.is_empty() {
        return Ok(());
    }
    Err(Failure::standing("accepts outside the one listen owner, crates/serve/src/listen.rs (docs/defects.md row 58)", &sites))
}

#[test]
fn no_runtime_is_made_outside_its_one_owner() -> Result<(), Failure> {
    let sites = ban::runtimes_in_workspace(&root())?;
    if sites.is_empty() {
        return Ok(());
    }
    Err(Failure::standing("tokio runtimes made outside their one owner, crates/serve/src/runtime.rs (run_to_end, run_to_end_on)", &sites))
}

#[test]
fn control_every_planted_runtime_is_caught_at_its_line() -> Result<(), Failure> {
    let dir = fixtures().join("runtimes");
    let found = ban::runtimes_in_dir(&dir, &fixtures(), &dir.join("owner.rs"))?;
    let file = "runtimes/planted.rs";
    let want = vec![
        planted(file, 3, "Builder::new_multi_thread", Shape::RuntimeMade),
        planted(file, 6, "Builder::new_current_thread", Shape::RuntimeMade),
        planted(file, 9, "Runtime::new", Shape::RuntimeMade),
        planted(file, 11, "tokio::main", Shape::RuntimeMade),
    ];
    if found == want {
        return Ok(());
    }
    Err(Failure::unequal("the planted runtimes, caught exactly (the owner, a handle of a running runtime and test code must pass)", &want, &found))
}

#[test]
fn no_derive_names_copy_in_the_workspace() -> Result<(), Failure> {
    let sites = ban::copies_in_workspace(&root())?;
    if sites.is_empty() {
        return Ok(());
    }
    Err(Failure::standing("derives that name Copy under crates/, tests/ or tools/ (docs/founder-rulings.md, 2026-12-23)", &sites))
}

#[test]
fn control_every_planted_line_cite_is_caught_at_its_line() -> Result<(), Failure> {
    let found = line_cites_in_dir(&fixtures().join("line-cites"), &fixtures(), &[])?;
    let file = "line-cites/planted.txt";
    let want = vec![
        planted(file, 2, "founder-rulings.md:12", Shape::LineCite),
        planted(file, 3, "founder-rulings.md:3-5", Shape::LineCite),
        planted(file, 6, "founder-rulings.md:7", Shape::LineCite),
        planted(file, 6, "founder-rulings.md:8", Shape::LineCite),
        planted(file, 8, "founder-rulings.md:23", Shape::LineCite),
    ];
    if found == want {
        return Ok(());
    }
    Err(Failure::unequal("the planted line cites, caught exactly (a cite by topic and a colon before a word must pass)", &want, &found))
}
