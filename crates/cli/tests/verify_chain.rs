//! `jowgik verify chain` over an export of format 2 (`contract::export`; docs/defects.md V1, V2): the binary reads three files, the
//! sealer's public key, the head it signed and the export, and calls no server. The blocks are made by the seal's own `Tip::seal`, the
//! head is signed by the sealer's own key and the export is the contract's own answer, so no block, head or signature is made by hand.
//! Bars: correct (a history that holds is walked to its signed head), immutable (a changed block, and a history sealed again after its
//! head was signed, are each refused by the block's number). Every refusal is held to its exact code. Tests use no assert macro
//! (clippy.toml): each returns `Result<(), Failure>`.

use base::id::{self, Uuid};
use base::leaf::{Domain, Field};
use contract::anchored::HeadAnswer;
use contract::export::{ExportDumpAnswer, Format, HistoryAnswer};
use contract::wire;
use seal::block::Block;
use seal::head::Head;
use seal::leaves::Leaves;
use seal::table::Table;
use seal::tip::Tip;
use seal::wall_root::WallRoot;
use seal::written::Written;
use sealer::signing::Sealer;
use serde::Serialize;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::Stdio;
use support::failure::Failure;

/// How many commits each history of these tests holds.
const COMMITS: i64 = 3;

/// The seed of the sealer's key.
const SEED: [u8; 32] = [7; 32];

/// A folder of one test's files, removed with it.
struct Folder {
    path: PathBuf,
}

impl Folder {
    fn new() -> Result<Self, Failure> {
        let path = std::env::temp_dir().join(format!("jowgik-cli-verify-chain-{}", id::issue()));
        std::fs::create_dir(&path).map_err(|why| Failure::file(&path, why))?;
        Ok(Self { path })
    }

    /// `bytes` in the file `name` of this folder: the file's path.
    fn holding(&self, name: &str, bytes: &[u8]) -> Result<String, Failure> {
        let path = self.path.join(name);
        std::fs::write(&path, bytes).map_err(|why| Failure::file(&path, why))?;
        path.to_str().map(String::from).ok_or_else(|| Failure::missing("text in a file's path", &path))
    }

    /// `answer` as the front writes it, in the file `name` of this folder: the file's path.
    fn answered(&self, name: &str, answer: &impl Serialize) -> Result<String, Failure> {
        self.holding(name, &serde_json::to_vec(answer)?)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _removed = std::fs::remove_dir_all(&self.path);
    }
}

/// The blocks of the commits 1 to `COMMITS` of `wall`. Each commit writes one leaf in every table of the record, so every table's name
/// is read back from the export; each commit after `kept` writes leaves of its own by `salt`, so two chains of one `kept` part there.
fn sealed(wall: Uuid, kept: i64, salt: i64) -> Result<Vec<Block>, Failure> {
    let mut tip = Tip::new(wall);
    let mut blocks = Vec::new();
    for commit in 1..=COMMITS {
        let salted = if commit > kept { salt } else { 0 };
        let leaf = Domain::Record.leaf(&[Field::Int(commit), Field::Int(salted)])?;
        let mut written = Written::of(Table::Transactions, Leaves::parse(vec![leaf])?);
        for table in Table::each().filter(|table| *table != Table::Transactions) {
            written = written.and(table, Leaves::parse(vec![leaf])?)?;
        }
        let (block, next) = tip.seal(&written, WallRoot::new()?.root())?;
        tip = next;
        blocks.push(block);
    }
    Ok(blocks)
}

/// The export of `wall` in format 2, holding `blocks`.
fn exported(wall: Uuid, blocks: &[Block]) -> ExportDumpAnswer {
    let stored: Vec<_> = blocks.iter().cloned().map(Block::stored).collect();
    let history = HistoryAnswer::of(stored.iter(), &[], Vec::new());
    ExportDumpAnswer { wall: wall.to_string(), through: COMMITS, format: Format::SignedHistory.number(), statements: Vec::new(), history: Some(history) }
}

/// The last block of `blocks`.
fn last(blocks: &[Block]) -> Result<&Block, Failure> {
    blocks.last().ok_or_else(|| Failure::missing("last block", blocks))
}

/// One run of `jowgik verify chain`: whether it exited 0, and what it printed on stdout and stderr.
#[derive(Debug)]
struct Ran {
    success: bool,
    out: String,
    err: String,
}

impl Ran {
    /// `verify chain` of `export` against the head of `signed`, which the sealer of its wall signs here.
    fn of(signed: &Block, export: &ExportDumpAnswer) -> Result<Self, Failure> {
        let folder = Folder::new()?;
        let sealer = Sealer::for_wall(signed.wall(), SEED);
        let key = folder.holding("sealer.pub", sealer.key().as_bytes())?;
        let head = folder.answered("head.json", &HeadAnswer::of(&sealer.sign(&Head::of(signed))?))?;
        let history = folder.answered("export.json", export)?;
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_jowgik"))
            .args(["verify", "chain", "--sealer", &key, "--head", &head, "--history", &history])
            .stdin(Stdio::null())
            .output()?;
        Ok(Self { success: output.status.success(), out: std::str::from_utf8(&output.stdout)?.to_owned(), err: std::str::from_utf8(&output.stderr)?.to_owned() })
    }

    /// The run printed `want` and exited 0.
    fn printed(&self, want: &Value) -> Result<(), Failure> {
        if !self.success {
            return Err(Failure::missing("success of verify chain", self));
        }
        let got: Value = serde_json::from_str(&self.out)?;
        if got == *want { Ok(()) } else { Err(Failure::unequal("what verify chain prints", want, &got)) }
    }

    /// The run printed no answer and was refused with `code`: the refusal's words.
    fn refused(&self, code: &str) -> Result<String, Failure> {
        if self.success || !self.out.is_empty() {
            return Err(Failure::missing("refusal of verify chain", self));
        }
        let refusal: Value = serde_json::from_str(&self.err)?;
        if refusal.get("code").and_then(Value::as_str) != Some(code) {
            return Err(Failure::unequal("the refusal's code", code, &refusal));
        }
        refusal.get("message").and_then(Value::as_str).map(String::from).ok_or_else(|| Failure::missing("message", &refusal))
    }

    /// The chain was refused as not intact (JG720), and the one finding is that the block numbered `sequence` changed.
    fn names_changed(&self, sequence: i64) -> Result<(), Failure> {
        let said = self.refused("JG720")?;
        let want = format!("findings: [BlockChanged {{ sequence: {sequence} }}]");
        if said.contains(&want) { Ok(()) } else { Err(Failure::unequal("the one finding", &want, &said)) }
    }
}

/// A history of format 2 is walked from its first block to the head the sealer signed, every table of the record read back by name.
#[test]
fn correct_a_history_of_format_2_is_walked_to_its_signed_head() -> Result<(), Failure> {
    let wall = id::issue();
    let blocks = sealed(wall, COMMITS, 0)?;
    let signed = last(&blocks)?;
    let end = json!({"number": COMMITS, "head": wire::base64(&signed.head())});
    let published = json!({"wall": wall.to_string(), "number": COMMITS, "head": wire::base64(&signed.head())});
    Ran::of(signed, &exported(wall, &blocks))?.printed(&json!({"check": "chain", "wall": wall.to_string(), "blocks": COMMITS, "last": end, "published": published}))
}

/// A history with one block changed is refused, and the finding names that block and no other.
#[test]
fn immutable_a_history_with_one_block_changed_is_refused_by_its_number() -> Result<(), Failure> {
    let wall = id::issue();
    let blocks = sealed(wall, COMMITS, 0)?;
    let mut export = exported(wall, &blocks);
    let changed = export.history.as_mut().and_then(|history| history.blocks.iter_mut().find(|block| block.sequence == 2));
    match changed {
        Some(block) => block.wall_root = wire::base64(&[1; 32]),
        None => return Err(Failure::missing("block 2", &blocks)),
    }
    Ran::of(last(&blocks)?, &export)?.names_changed(2)
}

/// A history sealed again after its first commit holds together by itself, and is refused at the number whose head the sealer signed.
#[test]
fn immutable_a_history_sealed_again_is_refused_against_the_signed_head() -> Result<(), Failure> {
    let wall = id::issue();
    let signed = sealed(wall, COMMITS, 0)?;
    let again = sealed(wall, 1, 9)?;
    Ran::of(last(&again)?, &exported(wall, &again))?.printed(&json!({
        "check": "chain",
        "wall": wall.to_string(),
        "blocks": COMMITS,
        "last": {"number": COMMITS, "head": wire::base64(&last(&again)?.head())},
        "published": {"wall": wall.to_string(), "number": COMMITS, "head": wire::base64(&last(&again)?.head())},
    }))?;
    Ran::of(last(&signed)?, &exported(wall, &again))?.names_changed(COMMITS)
}

/// A history of format 1 holds no block, so it is refused with its format (JG1614) and never read as a wall with no blocks; a block
/// that names no table of the record is refused as that (JG732).
#[test]
fn correct_a_history_without_blocks_or_with_an_unknown_table_is_refused() -> Result<(), Failure> {
    let wall = id::issue();
    let blocks = sealed(wall, COMMITS, 0)?;
    let signed = last(&blocks)?;
    let tables = ExportDumpAnswer { format: Format::Tables.number(), history: None, ..exported(wall, &blocks) };
    let said = Ran::of(signed, &tables)?.refused("JG1614")?;
    if !said.contains("format 1") {
        return Err(Failure::missing("format of the history refused", &said));
    }
    let mut export = exported(wall, &blocks);
    let named = export.history.as_mut().and_then(|history| history.blocks.first_mut()).and_then(|block| block.entries.first_mut());
    match named {
        Some(entry) => entry.table = String::from("no_table"),
        None => return Err(Failure::missing("table of the first block", &blocks)),
    }
    Ran::of(signed, &export)?.refused("JG732").map(|_said| ())
}
