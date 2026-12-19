//! What a commit reaches, from the rows just written.

use crate::refusal::Refusal;
use crate::sealing::Reach;
use crate::sheet::Sheet;
use base::id::Uuid;
use base::mark::Read;
use seal::refusal::Refusal as SealRefusal;
use transaction::Header;

impl Sheet {
    /// What the commit of `transaction` reaches, from the rows just written in this database transaction.
    ///
    /// # Errors
    /// `CommitTransactionNotStored` when the transaction has no row; the unit's refusal of a row.
    pub(super) fn reach_of(&self, transaction: Uuid) -> Result<Reach, Refusal> {
        let keys = [transaction];
        let headers: Vec<Header<crate::cause::Cause, Read>> = self.wrote(&keys)?;
        let header = headers.first().ok_or(SealRefusal::CommitTransactionNotStored)?;
        let actions: Vec<action::Row<Read>> = self.wrote(&keys)?;
        let versions: Vec<node::VersionRow<Read>> = self.wrote(&keys)?;
        Reach::of(header, &actions, &versions)
    }
}
