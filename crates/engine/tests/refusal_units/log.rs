//! The units of a refused move are sealed in the wall's log of them (design.md E5): the wall's own block counts nothing of them, the log
//! holds one block of them, and a head signed of the log beyond what is stored is found.

use crate::scene::{MOVE, Stuck};
use base::id::Uuid;
use base::leaf::{Domain, Field};
use engine::refusal::Refusal;
use engine::walls::Walls;
use fixture::outcome::{refused, run};
use seal::block::Entry;
use seal::leaves::Leaves;
use seal::publish::Publication;
use seal::refusal_log::log_of;
use seal::table::Table;
use seal::tip::Tip;
use seal::verify::{Chain, Finding, Verdict};
use seal::wall_root::WallRoot;
use seal::written::Written;
use sealer::signing::{Outcome, Sealer};
use sealer::store::MemoryHeads;
use support::failure::{Failure, none, same};

/// The log of `wall` as the sealer reads it.
async fn log(walls: &Walls, wall: Uuid) -> Result<Chain, Failure> {
    for logged in walls.stored_refusal_logs().await? {
        if logged.wall() == wall {
            return Ok(logged.chain()?);
        }
    }
    Err(Failure::missing("log of the wall", &wall))
}

/// `log` with one block more, as the store would hold it had one more refusal been sealed.
fn longer(log: &Chain) -> Result<Chain, Failure> {
    let tip = match log.clone().intact(&Publication::Nothing)? {
        Verdict::Intact(intact) => Tip::after(&intact),
        tampered @ Verdict::Tampered(_) => return Err(Failure::unequal("the log alone", "intact", &tampered)),
    };
    let leaves = Leaves::parse(vec![Domain::Record.leaf(&[Field::Int(1)])?])?;
    let (block, _next) = tip.seal(&Written::of(Table::Commands, leaves), WallRoot::new()?.root())?;
    let mut blocks = log.blocks().to_vec();
    blocks.push(block.stored());
    Ok(Chain::of(log.wall(), blocks))
}

#[test]
fn audited_the_units_are_sealed_in_the_log_and_a_log_shorter_than_its_signed_head_is_found() -> Result<(), Failure> {
    run(async {
        let stuck = Box::pin(Stuck::made()).await?;
        let (walls, writer) = (&stuck.lane.walls, &stuck.founded.writer);
        let wall = writer.wall();
        same("the blocks of the log before a move is refused", &log(walls, wall).await?.blocks().len(), &0)?;
        let _first = refused(writer.apply(stuck.moving()?).await, &MOVE, "the move")?;
        // The wall's block counts the one command of the refusal, as a build that knows no unit row counts it.
        let blocks = walls.stored_chain(writer).await?;
        let commands = blocks.blocks().last().and_then(|block| block.entry(&Table::Commands)).map(Entry::count);
        same("the commands the refusal's own block counts", &commands, &Some(1))?;
        let units = log(walls, wall).await?;
        same("the id the log is chained under", &units.wall(), &log_of(wall)?)?;
        let counted: Vec<Option<i64>> = units.blocks().iter().map(|block| block.entry(&Table::Commands).map(Entry::count)).collect();
        same("the units each block of the log counts", &counted, &vec![Some(i64::try_from(stuck.sold.len())?)])?;
        let sealer = Sealer::for_wall(wall, [7_u8; 32]);
        let mut heads = MemoryHeads::signed_by(sealer.key());
        let _signed = sealer.seal_log(blocks.clone(), &mut heads).await?;
        same("the heads signed of the log", &sealer.seal_log(units.clone(), &mut heads).await?, &Outcome::Signed(1))?;
        none("what the wall and its log hold against their signed heads", walls.verify_anchored(writer, &heads, &sealer.key()).await?.findings())?;
        // A head of a second block, signed while the store holds one: what the store holds after the log's last block was taken out.
        let mut ahead = MemoryHeads::signed_by(sealer.key());
        let _signed = sealer.seal_log(blocks, &mut ahead).await?;
        same("the heads signed of the longer log", &sealer.seal_log(longer(&units)?, &mut ahead).await?, &Outcome::Signed(2))?;
        let found = walls.verify_anchored(writer, &ahead, &sealer.key()).await?;
        let want: Vec<Finding<Refusal>> = vec![Finding::RowOrphaned { table: Table::Commands, key: log_of(wall)? }];
        same("what a log below its signed head is found as", found.findings(), want.as_slice())
    })
}
