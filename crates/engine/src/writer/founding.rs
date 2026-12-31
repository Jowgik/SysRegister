//! Founds the wall.

use super::applying::Applying;
use super::precheck::Precheck;
use crate::command::Command;
use crate::founded::FoundedRow;
use crate::outcome::Outcome;
use crate::refusal::{Refusal, Unfounded};
use crate::sheet::Sheet;
use crate::store::Walled;
use store::stored::Sink;
use trigger::key::{KeyRow, PublicKey};

impl Applying {
    /// The wall's founding: its first origin key begins at the wall's beginning on its clock, and the founding act, the first
    /// agent's signed command, is decided and written after it, in the same database transaction (design.md E2: no act is
    /// exempt from the gate, the founding act included). Nothing is kept of a founding that fails in the engine.
    pub(super) async fn found(&mut self, first: PublicKey, founding: Command) -> Result<Outcome, Refusal> {
        let (last, tip, ticker, attempts) = (self.last.clone(), self.tip.clone(), self.ticker.clone(), self.attempts.clone());
        let mut link = self.pool.acquire().await?;
        let founded = self.found_in(&mut link, first, &founding).await;
        let result = match founded {
            Ok(Founding { outcome: outcome @ Outcome::Applied(_), sheet }) => match Walled::batch(&mut link, self.wall).await {
                Ok(transaction) => sheet.send(transaction).await.map(|()| outcome),
                Err(failure) => Err(failure),
            },
            Ok(Founding { outcome: Outcome::Refused(refused), sheet: _unsent }) => Err(Refusal::FoundingNotApplied(Unfounded::Refused(refused.cause()))),
            Ok(Founding { outcome: Outcome::Repeated(repeated), sheet: _unsent }) => Err(Refusal::FoundingNotApplied(Unfounded::Refused(repeated.cause()))),
            Ok(Founding { outcome: Outcome::Unproven(refusal), sheet: _unsent }) => Err(Refusal::FoundingNotApplied(Unfounded::Unproven(refusal))),
            Err(failure) => Err(failure),
        };
        drop(link);
        if result.is_err() {
            self.last = last;
            self.tip = tip;
            self.ticker = ticker;
            self.attempts = attempts;
        }
        self.watched(result).await
    }

    /// The first key and the founding act in one sheet: the key is held by the writer before the act's trigger is proven against
    /// the wall's keys. The wall's row of the founded walls is in it too, so the record lists a wall exactly when it holds its founding
    /// act. The sheet is returned to be sent, and is sent whole or not at all.
    async fn found_in(&mut self, link: &mut sqlx::pool::PoolConnection<sqlx::Postgres>, first: PublicKey, founding: &Command) -> Result<Founding, Refusal> {
        let at = self.ticker.beginning(link).await?;
        let mut sheet = Sheet::begin(self.wall, &self.keys, at).await?;
        let row = KeyRow::new(self.wall, founding.content().transaction(), first, at)?;
        sheet.put(&row)?;
        sheet.put(&FoundedRow::of(self.wall, founding.content().transaction()))?;
        self.memory.keep_keys((vec![row.kept()], Vec::new()));
        self.keep_origin(self.memory.origin_keys(self.wall)?);
        let mut sealing = Vec::new();
        let outcome = self.step_command(&mut sheet, founding, &Precheck::Whole, &mut sealing)?;
        self.close(&mut sheet, &sealing)?;
        Ok(Founding { outcome, sheet })
    }
}

/// A founding act decided and not yet sent (`Applying::found_in`).
#[derive(Debug)]
pub struct Founding {
    /// The founding act's outcome.
    outcome: Outcome,
    /// The rows to send, whole or not at all.
    sheet: Sheet,
}
