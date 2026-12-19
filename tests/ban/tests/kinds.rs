//! Zero-cost abstractions in the kind crates (docs/design/rust-properties.md; founder, 2026-11-17: "speed first"): no trait
//! object, heap box, reference count or leak stands in crates/unit or in the engine's kinds module, outside comments. Its
//! twin for the atoms is `zero_cost_abstractions_no_dyn_box_rc_arc_or_leak_in_the_atoms` in ban.rs, which reads the same shapes.

use std::path::{Path, PathBuf};

use ban::{Failure, Site, indirections_in_dir};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

#[test]
fn zero_cost_abstractions_no_dyn_box_rc_arc_or_leak_in_the_kind_crates() -> Result<(), Failure> {
    let root = root();
    let mut sites = indirections_in_dir(&root.join("crates").join("unit").join("src"), &root)?;
    sites.extend(indirections_in_dir(&root.join("crates").join("engine").join("src").join("kinds"), &root)?);
    sites.extend(indirections_in_dir(&root.join("crates").join("engine").join("src").join("kind_rules"), &root)?);
    let timed = std::fs::read_to_string(root.join("crates").join("engine").join("src").join("timed.rs"))
        .map_err(|why| Failure::new(format!("crates/engine/src/timed.rs: not read: {why}")))?;
    sites.extend(ban::indirections_in_source("crates/engine/src/timed.rs", &timed));
    sites.extend(indirections_in_dir(&root.join("crates").join("engine").join("src").join("timed"), &root)?);
    sites.extend(indirections_in_dir(&root.join("crates").join("operators").join("src"), &root)?);
    let sites = ban::without_required_boxes(sites);
    if sites.is_empty() {
        return Ok(());
    }
    let lines: Vec<String> = sites.iter().map(Site::to_string).collect();
    Err(Failure::new(format!(
        "zero-cost abstractions (docs/design/rust-properties.md): {} indirection(s) stand in crates/unit or crates/engine/src/kinds:\n{}\n",
        sites.len(),
        lines.join("\n")
    )))
}
