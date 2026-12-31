//! The seal's speed and memory (founder-rulings.md#hash-and-seal, "3. test it for bars, speed and memory"): 200,000
//! leaves spread over commits of 1, 10 and 100 leaves; how many blocks a second the writer seals, how many a second
//! verifying checks, and the bytes the blocks and the observed leaves hold, computed from the types' own sizes so the measure
//! is the same on every platform (founder, 2026-11-14: "drop proc. make it platform agnostic"), each printed with the measured
//! numbers (run with `--nocapture`). The floor is design/rulings.md R15: 500 writes a second; sealing a commit must not be
//! slower than 500 blocks a second. The check is alone in its file so its process holds nothing of another check, and each
//! size runs in a process of its own, so its rates are measured with nothing of another size held. It is its own file, so it
//! repeats the few helpers it needs. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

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
use support::failure::Failure;
use std::io::Write as _;
use std::mem::size_of;
use std::process::Command;
use std::time::{Duration, Instant};
use base::id;
use base::leaf::{Domain, Field};
use seal::verify::Observed;
use seal::verify::Compared;


const TOTAL: usize = 200_000;
const FLOOR_BLOCKS_A_SECOND: u128 = 500;

fn wall_root() -> Result<[u8; 32], Failure> {
    Ok(WallRoot::new()?.root())
}

fn per_second(items: usize, elapsed: Duration) -> Result<u128, Failure> {
    let items = u128::try_from(items)?;
    let micros = elapsed.as_micros().max(1);
    items.checked_mul(1_000_000).and_then(|scaled| scaled.checked_div(micros)).ok_or_else(|| Failure::overflow("a rate"))
}

fn leaf(number: i64) -> Result<[u8; 32], Failure> {
    Ok(Domain::Record.leaf(&[Field::Int(number)])?)
}

fn held_by_blocks(blocks: &[Block]) -> Result<usize, Failure> {
    let past = || Failure::overflow("the blocks' bytes");
    let mut held = 0_usize;
    for block in blocks {
        held = held.checked_add(size_of::<Block>()).ok_or_else(past)?;
        for table in block.entries().keys() {
            held = held.checked_add(size_of::<Entry>()).and_then(|sum| sum.checked_add(table.clone().name().len())).ok_or_else(past)?;
        }
    }
    Ok(held)
}

fn held_by_observed(observed: &[Observed<std::convert::Infallible>], leaves: usize, table_name: usize) -> Result<usize, Failure> {
    let past = || Failure::overflow("the observed commits' bytes");
    let per_commit = size_of::<Observed<std::convert::Infallible>>().checked_add(size_of::<(Table, Leaves)>()).and_then(|sum| sum.checked_add(table_name)).ok_or_else(past)?;
    let commits = observed.len().checked_mul(per_commit).ok_or_else(past)?;
    leaves.checked_mul(size_of::<[u8; 32]>()).and_then(|bytes| commits.checked_add(bytes)).ok_or_else(past)
}

fn scenario(per_commit: usize, all: &[[u8; 32]], wall: Uuid, table: &Table) -> Result<(), Failure> {
    let commits = all.len().div_ceil(per_commit);
    let start = Instant::now();
    let mut tip = Tip::new(wall);
    let mut blocks = Vec::with_capacity(commits);
    for chunk in all.chunks(per_commit) {
        let leaves = Leaves::parse(chunk.to_vec())?;
        let rows = Written::of(table.clone(), leaves);
        let (block, next) = tip.seal(&rows, wall_root()?)?;
        tip = next;
        blocks.push(block);
    }
    let sealed = start.elapsed();

    let mut observed = Vec::with_capacity(commits);
    for (number, chunk) in (1_i64..).zip(all.chunks(per_commit)) {
        let commit = sequence::parse(number)?;
        let leaves = Leaves::parse(chunk.to_vec())?;
        let rows = Written::of(table.clone(), leaves);
        observed.push(Observed::<std::convert::Infallible>::of(commit, rows)?);
    }
    let last = blocks.last().ok_or_else(|| Failure::missing("sealed block", &blocks))?;
    let signer = Sealer::for_wall(last.wall(), [7_u8; 32]);
    let latest = signer.sign(&Head::of(last))?;
    let published = Publication::Latest(latest.published(&signer.key())?);
    let chain = Chain::of(wall, blocks.iter().cloned().map(Block::stored).collect());

    let start = Instant::now();
    let report = chain.verify(&observed, &[], &published)?;
    let verified = start.elapsed();
    if !report.findings().is_empty() {
        return Err(Failure::unequal("the findings of an untouched chain", "none", report.findings()).within(&per_commit));
    }
    if report.blocks() != commits || report.commits() != Compared::Commits(commits) {
        return Err(Failure::unequal("the blocks and commits checked", &(commits, Compared::Commits(commits)), &(report.blocks(), report.commits())));
    }

    let seal_rate = per_second(commits, sealed)?;
    let verify_rate = per_second(commits, verified)?;
    let leaf_rate = per_second(all.len(), sealed)?;
    let held_blocks = held_by_blocks(&blocks)?;
    let held_leaves = held_by_observed(&observed, all.len(), table.clone().name().len())?;
    writeln!(
        std::io::stdout().lock(),
        "seal {per_commit:>3} leaves a commit: {commits:>6} blocks, sealed in {} ms = {seal_rate} blocks/s, {leaf_rate} leaves/s; \
         verified in {} ms = {verify_rate} blocks/s; blocks hold {held_blocks} bytes ({} a block), observed leaves {held_leaves} bytes",
        sealed.as_millis(),
        verified.as_millis(),
        held_blocks.checked_div(commits).ok_or_else(|| Failure::missing("commit", &commits))?,
    )?;
    if seal_rate < FLOOR_BLOCKS_A_SECOND {
        return Err(Failure::unequal("the blocks sealed a second, at or over R15's floor", &FLOOR_BLOCKS_A_SECOND, &seal_rate));
    }
    Ok(())
}

/// The one size this process measures: set by the check below for each child it starts.
const SIZE: &str = "SEAL_SPEED_COMMIT_SIZE";

/// One size, in a process of its own, so each size's rates are measured with nothing of another size held. Without `SIZE` set it
/// measures nothing.
#[test]
fn speed_and_memory_one_size_in_its_own_process() -> Result<(), Failure> {
    let size = match std::env::var(SIZE) {
        Ok(text) => text,
        Err(std::env::VarError::NotPresent) => return Ok(()),
        Err(unread @ std::env::VarError::NotUnicode(_)) => return Err(Failure::variable(SIZE, unread)),
    };
    let per_commit = size.parse::<usize>()?;
    let wall = id::issue();
    let table = Table::UnitVersions;
    let total = i64::try_from(TOTAL)?;
    let all = (0..total).map(leaf).collect::<Result<Vec<[u8; 32]>, Failure>>()?;
    scenario(per_commit, &all, wall, &table)
}

#[test]
fn speed_and_memory_200000_leaves_over_commits_of_1_10_and_100_leaves() -> Result<(), Failure> {
    let me = std::env::current_exe()?;
    for per_commit in [1_usize, 10, 100] {
        let output = Command::new(&me)
            .args(["speed_and_memory_one_size_in_its_own_process", "--exact", "--nocapture", "--test-threads=1"])
            .env(SIZE, per_commit.to_string())
            .output()
            .map_err(|error| Failure::file(&me, error))?;
        // The harness prints "test <name> ... " before the check's own line, so the line is read from its marker on.
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            if let Some(at) = line.find("seal ")
                && let Some(rest) = line.get(at..)
                && rest.contains(" leaves a commit:")
            {
                writeln!(std::io::stdout().lock(), "{rest}")?;
            }
        }
        if !output.status.success() {
            let said = (output.status, String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
            return Err(Failure::unequal("the measuring process", "success", &said).within(&per_commit));
        }
    }
    Ok(())
}
