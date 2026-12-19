//! The seal's speed and memory (founder-rulings.md#hash-and-seal, "3. test it for bars, speed and memory"): 200,000
//! leaves spread over commits of 1, 10 and 100 leaves; how many blocks a second the writer seals, how many a second
//! verifying checks, and the bytes the blocks and the observed leaves hold, computed from the types' own sizes so the measure
//! is the same on every platform (founder, 2026-11-14: "drop proc. make it platform agnostic"), each printed with the measured
//! numbers (run with `--nocapture`). The floor is design/rulings.md R15: 500 writes a second; sealing a commit must not be
//! slower than 500 blocks a second. The check is alone in its file so its process holds nothing of another check, and each
//! size runs in a process of its own, so its rates are measured with nothing of another size held. It is its own file, so it
//! repeats the few helpers it needs. Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.

use base::id::Uuid;
use seal::block::{Block, Entry};
use seal::leaves::Leaves;
use seal::head::Head;
use seal::publish::Publication;
use seal::sequence;
use seal::table::Table;
use seal::tip::Tip;
use seal::verify::Chain;

use seal::wall_root::WallRoot;
use seal::written::Written;
use sealer::signing::Sealer;
use std::mem::size_of;
use std::process::Command;
use std::time::{Duration, Instant};
use base::id;
use base::leaf::{Domain, Field};
use seal::verify::Observed;
use seal::verify::Compared;


const TOTAL: usize = 200_000;
const FLOOR_BLOCKS_A_SECOND: u128 = 500;

fn fail<E: std::fmt::Debug>(what: &str, refusal: &E) -> String {
    format!("{what}: {refusal:?}")
}

fn wall_root() -> Result<[u8; 32], String> {
    WallRoot::new().map(|tree| tree.root()).map_err(|refusal| fail("an empty wall's root", &refusal))
}

fn per_second(items: usize, elapsed: Duration) -> Result<u128, String> {
    let items = u128::try_from(items).map_err(|error| fail("a count", &error))?;
    let micros = elapsed.as_micros().max(1);
    items.checked_mul(1_000_000).and_then(|scaled| scaled.checked_div(micros)).ok_or_else(|| String::from("a rate overflowed"))
}

fn leaf(number: i64) -> Result<[u8; 32], String> {
    Domain::Record.leaf(&[Field::Int(number)]).map_err(|refusal| fail("a leaf", &refusal))
}

fn held_by_blocks(blocks: &[Block]) -> usize {
    blocks
        .iter()
        .map(|block| {
            let tables: usize = block.entries().keys().map(|table| size_of::<Entry>().saturating_add(table.clone().name().len())).sum();
            size_of::<Block>().saturating_add(tables)
        })
        .sum()
}

fn held_by_observed(observed: &[Observed<std::convert::Infallible>], leaves: usize, table_name: usize) -> usize {
    let per_commit = size_of::<Observed<std::convert::Infallible>>().saturating_add(size_of::<(Table, Leaves)>()).saturating_add(table_name);
    observed.len().saturating_mul(per_commit).saturating_add(leaves.saturating_mul(size_of::<[u8; 32]>()))
}

fn scenario(per_commit: usize, all: &[[u8; 32]], wall: Uuid, table: &Table) -> Result<(), String> {
    let commits = all.len().div_ceil(per_commit);
    let start = Instant::now();
    let mut tip = Tip::new(wall);
    let mut blocks = Vec::with_capacity(commits);
    for chunk in all.chunks(per_commit) {
        let leaves = Leaves::parse(chunk.to_vec()).map_err(|refusal| fail("a commit's leaves", &refusal))?;
        let rows = Written::of(table.clone(), leaves);
        let (block, next) = tip.seal(&rows, wall_root()?).map_err(|refusal| fail("sealing", &refusal))?;
        tip = next;
        blocks.push(block);
    }
    let sealed = start.elapsed();

    let mut observed = Vec::with_capacity(commits);
    for (number, chunk) in (1_i64..).zip(all.chunks(per_commit)) {
        let commit = sequence::parse(number).map_err(|refusal| fail("a number", &refusal))?;
        let leaves = Leaves::parse(chunk.to_vec()).map_err(|refusal| fail("observed leaves", &refusal))?;
        let rows = Written::of(table.clone(), leaves);
        observed.push(Observed::<std::convert::Infallible>::of(commit, rows).map_err(|refusal| fail("an observed commit", &refusal))?);
    }
    let last = blocks.last().ok_or_else(|| String::from("no block was sealed"))?;
    let sealer = Sealer::for_wall(last.wall(), [7_u8; 32]);
    let signed = sealer.sign(&Head::of(last)).map_err(|refusal| fail("a signed head", &refusal))?;
    let published = Publication::Latest(signed.published(&sealer.key()).map_err(|refusal| fail("a signed head", &refusal))?);
    let chain = Chain::of(wall, blocks.iter().cloned().map(Block::stored).collect());

    let start = Instant::now();
    let report = chain.verify(&observed, &[], &published).map_err(|refusal| fail("verifying", &refusal))?;
    let verified = start.elapsed();
    if !report.findings().is_empty() {
        return Err(format!("an untouched chain of {per_commit}-leaf commits gave findings: {:?}", report.findings()));
    }
    if report.blocks() != commits || report.commits() != Compared::Commits(commits) {
        return Err(format!("{commits} commits, but {} blocks and commits {:?} checked", report.blocks(), report.commits()));
    }

    let seal_rate = per_second(commits, sealed)?;
    let verify_rate = per_second(commits, verified)?;
    let leaf_rate = per_second(all.len(), sealed)?;
    let held_blocks = held_by_blocks(&blocks);
    let held_leaves = held_by_observed(&observed, all.len(), table.clone().name().len());
    println!(
        "seal {per_commit:>3} leaves a commit: {commits:>6} blocks, sealed in {} ms = {seal_rate} blocks/s, {leaf_rate} leaves/s; \
         verified in {} ms = {verify_rate} blocks/s; blocks hold {held_blocks} bytes ({} a block), observed leaves {held_leaves} bytes",
        sealed.as_millis(),
        verified.as_millis(),
        held_blocks.checked_div(commits).ok_or_else(|| String::from("no commits"))?,
    );
    if seal_rate < FLOOR_BLOCKS_A_SECOND {
        return Err(format!("sealing {seal_rate} blocks a second is under R15's floor of {FLOOR_BLOCKS_A_SECOND}"));
    }
    Ok(())
}

/// The one size this process measures: set by the check below for each child it starts.
const SIZE: &str = "SEAL_SPEED_COMMIT_SIZE";

/// One size, in a process of its own, so each size's rates are measured with nothing of another size held. Without `SIZE` set it
/// measures nothing.
#[test]
fn speed_and_memory_one_size_in_its_own_process() -> Result<(), String> {
    let size = match std::env::var(SIZE) {
        Ok(text) => text,
        Err(std::env::VarError::NotPresent) => return Ok(()),
        Err(std::env::VarError::NotUnicode(raw)) => return Err(format!("{SIZE} is not text: {raw:?}")),
    };
    let per_commit = size.parse::<usize>().map_err(|error| fail(SIZE, &error))?;
    let wall = id::issue();
    let table = Table::UnitVersions;
    let total = i64::try_from(TOTAL).map_err(|error| fail("the total", &error))?;
    let all = (0..total).map(leaf).collect::<Result<Vec<[u8; 32]>, String>>()?;
    scenario(per_commit, &all, wall, &table)
}

#[test]
fn speed_and_memory_200000_leaves_over_commits_of_1_10_and_100_leaves() -> Result<(), String> {
    let me = std::env::current_exe().map_err(|error| fail("the test's own path", &error))?;
    for per_commit in [1_usize, 10, 100] {
        let output = Command::new(&me)
            .args(["speed_and_memory_one_size_in_its_own_process", "--exact", "--nocapture", "--test-threads=1"])
            .env(SIZE, per_commit.to_string())
            .output()
            .map_err(|error| fail("starting the measuring process", &error))?;
        // The harness prints "test <name> ... " before the check's own line, so the line is read from its marker on.
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            if let Some(at) = line.find("seal ")
                && let Some(rest) = line.get(at..)
                && rest.contains(" leaves a commit:")
            {
                println!("{rest}");
            }
        }
        if !output.status.success() {
            return Err(format!(
                "the {per_commit}-leaf commits failed: {}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ));
        }
    }
    Ok(())
}
