//! The proof of one act as its wall sealed it.

use crate::kind_rules::declaring::Declaring;
use crate::read::Read as Selecting;
use crate::refusal::Refusal;
use crate::sealing::Blocks;
use crate::walls::Walls;
use crate::writer::Writer;
use base::id::Uuid;
use base::mark::Read;
use seal::head::Anchored;
use seal::leaves::Leaves;
use seal::publish::Publication;
use seal::refusal::Refusal as SealRefusal;
use seal::tree::Tree;
use seal::verify::Verdict;
use store::stored::Cell;

impl Walls {
    /// The act of `transaction` as its wall sealed it (docs/design.md 4.7; ADR 0005 section 5): its action with its facts, the block
    /// that sealed it, the proof of the action's leaf among the leaves the commit wrote in the actions table, and the signature of
    /// the sealer over the block's head, read from the head store at the block's number. Each part is read from the wall's own rows
    /// and the head store through `signed_head`, the one reader of it; the block is given up by the chain the seal found intact,
    /// never copied. The result is held to `Declaring::proves` against the sealer's key before it is given: a caller is never shown a
    /// seal that does not hold.
    ///
    /// # Errors
    /// `TransactionWroteNoAction` when the transaction wrote no action in the wall; `TransactionNotSealed` (the seal's) when no block
    /// seals it; `ChainNotIntact` when the wall's blocks do not hold together; `HeadNotWritten` (the seal's) when the head store holds
    /// no head at the block's number; `signed_head`'s refusals; `Kind` with `Declaring::proves`'s rule; the database's refusal or the
    /// unit's refusal of a row.
    pub async fn declaring(&self, by: &Writer, transaction: Uuid) -> Result<Declaring, Refusal> {
        let named = Selecting::<action::Row<Read>>::of()?.equals(store::action::Column::Transaction, Cell::Id(transaction));
        let mut written: Vec<action::Row<Read>> = self.select(by, &named).await?;
        if written.is_empty() {
            return Err(Refusal::TransactionWroteNoAction);
        }
        let leaves = Leaves::parse(written.iter().map(action::Row::<Read>::leaf).collect())?;
        let proof = Tree::build(&leaves)?.proof(0)?;
        let row = written.swap_remove(0);
        let stated = Selecting::<action::fact::Row<'static, Read>>::of()?.equals(store::action::fact::Column::Action, Cell::Id(row.id()));
        let facts: Vec<action::fact::Row<'static, Read>> = self.select(by, &stated).await?;
        let action = row.assemble(facts.into_iter().map(action::fact::Row::into_fact).collect())?;

        let mut work = self.begin(by).await?;
        let blocks = Blocks::read(&mut work).await?;
        work.rollback().await?;
        let sequence = blocks.sealing(transaction).ok_or(SealRefusal::TransactionNotSealed)?;
        let intact = match blocks.chain.intact(&Publication::Nothing)? {
            Verdict::Intact(intact) => intact,
            Verdict::Tampered(report) => return Err(Refusal::ChainNotIntact(Box::new(report))),
        };
        let block = intact.into_block(sequence).ok_or(SealRefusal::TransactionNotSealed)?;
        let signature = match self.signed_head(by, sequence).await? {
            Anchored::Latest(head) => head.signature(),
            Anchored::Nothing => return Err(SealRefusal::HeadNotWritten.into()),
        };
        let declaring = Declaring::of(&action, block.stored(), proof, signature);
        let _proved = declaring.proves(self.anchor().key())?;
        Ok(declaring)
    }
}
