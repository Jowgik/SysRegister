//! The signed head a sealer tells its host (ADR 0014; docs/defects.md row 115): the line `Told` writes for it is read back as the same
//! head, whose signature still holds; a line changed, cut or of another form is refused; and only a head the head store took is told.

use base::id;
use contract::wire::Environment;
use seal::head::SignedHead;
use sealer::signing::Sealer;
use sealer::store::{HeadWriter, MemoryHeads};
use serve::sealing::{Taking, Told, Untold, drained};
use std::fmt::Debug;
use std::sync::Arc;
use support::failure::Failure;
use tokio::sync::Mutex;

fn same<T: Debug + PartialEq>(what: &'static str, got: &T, want: &T) -> Result<(), Failure> {
    if got == want { Ok(()) } else { Err(Failure::unequal(what, &want, &got)) }
}

/// A head at `number` signed by the sealer of `seed`.
fn signed(sealer: &Sealer, number: i64) -> Result<SignedHead, Failure> {
    let unsigned = SignedHead::parse(sealer.wall(), number, &[7; 32], &[0; 64])?;
    Ok(sealer.sign(unsigned.head())?)
}

/// What the line `bytes` tells: a line that tells nothing is the failure, its `Untold` kept.
fn told_by(bytes: &[u8]) -> Result<Told, Failure> {
    Told::parse(bytes).map_err(|untold| Failure::standing("why the line told nothing", &[untold]))
}

#[test]
fn a_signed_heads_line_is_read_back_as_the_same_head() -> Result<(), Failure> {
    let sealer = Sealer::for_wall(id::issue(), [3; 32]);
    for environment in [Environment::Sandbox, Environment::Live] {
        let told = Told::Sealed(environment, signed(&sealer, 4)?);
        let read = told_by(format!("{}\n", told.line()).as_bytes())?;
        same("the line read back", &read, &told)?;
        let Told::Sealed(_environment, head) = read else { return Err(Failure::missing("signed head in the line read", &told)) };
        same("its number, once its signature holds", &head.published(&sealer.key())?.sequence(), &4)?;
    }
    same("the uploaded line", &Told::parse(b"head store uploaded bytes 12\n"), &Ok(Told::Uploaded(12)))
}

#[test]
fn a_line_changed_or_cut_is_no_signed_head() -> Result<(), Failure> {
    let sealer = Sealer::for_wall(id::issue(), [3; 32]);
    let line = Told::Sealed(Environment::Live, signed(&sealer, 4)?).line();
    same("cut before its end of line", &Told::parse(line.as_bytes()), &Err(Untold::Unknown))?;
    same("another environment", &Told::parse(format!("{}\n", line.replace(" live ", " other ")).as_bytes()), &Err(Untold::NotAHead))?;
    same("a word beyond", &Told::parse(format!("{line} more\n").as_bytes()), &Err(Untold::NotAHead))?;
    let moved = told_by(format!("{}\n", line.replace(" 4 ", " 5 ")).as_bytes())?;
    let Told::Sealed(_environment, head) = moved else { return Err(Failure::missing("signed head in the line read", &line)) };
    same("another number under the same signature", &head.published(&sealer.key()), &Err(seal::refusal::Refusal::HeadSignatureRefused))
}

#[test]
fn only_a_head_the_store_took_is_told_and_once() -> Result<(), Failure> {
    support::project::run(async {
        let sealer = Sealer::for_wall(id::issue(), [3; 32]);
        let other = Sealer::for_wall(sealer.wall(), [4; 32]);
        let taken = Arc::new(Mutex::new(Vec::new()));
        let mut heads = Taking::over(MemoryHeads::signed_by(sealer.key()), Arc::clone(&taken));
        let first = signed(&sealer, 1)?;
        heads.write_head(first.clone()).await?;
        let foreign = signed(&other, 2)?;
        if heads.write_head(foreign.clone()).await.is_ok() {
            return Err(Failure::standing("a head another key signed, taken by the store", &[foreign]));
        }
        same("taken", &drained(&taken).await, &vec![first])?;
        same("taken after the drain", &drained(&taken).await, &Vec::new())
    })
}
