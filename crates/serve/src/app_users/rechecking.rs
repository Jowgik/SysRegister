//! The re-check, in a replay, of each ID token a wall keeps.

use super::step::Step;
use super::token_finding::{TokenFault, TokenFinding};
use crate::token::{IdToken, KeptKey};
use crate::{Front, Opened};
use base::fact::FactType;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::cause::Cause;
use engine::keys::ValueId;
use engine::read::Read;
use engine::recorded::{Entry, Record};
use engine::refusal::Refusal as EngineRefusal;
use record::fact::{FactRow, Stance};
use std::collections::{BTreeMap, BTreeSet};
use store::record::fact::FactColumn;
use store::stored::Cell;
use store::trigger::key::KeyColumn;
use transaction::Header;
use trigger::key::{KeyNamed, KeyRow};

/// The acts of `record` a kept token is looked up in, by the transaction: each act's place in the sequence and its transaction's header. A
/// repeated refusal wrote no fact, so it is none of them.
fn placed(record: &Record) -> BTreeMap<Uuid, (i64, &Header<Cause, Marked>)> {
    let mut acts = BTreeMap::new();
    for act in record.acts() {
        match act.entry() {
            Entry::Act(header, _kept) => {
                let _none = acts.insert(header.id(), (act.sequence(), header));
            }
            Entry::Repeat(_row, _cause, _history) => {}
        }
    }
    acts
}

impl Front {
    /// Every ID token the wall `opened`, whose acts `record` holds, keeps that is not proven again, in the order of the wall's sequence: each token a sign-in's act
    /// stated is opened and checked under the issuer's key of the id the act names, as the platform wall keeps it, and for the device's
    /// key the same act began. All of it is read from the record: the issuer is asked nothing. A token whose key was destroyed by an
    /// erasure is passed and stays erased (design.md section 9). A fact another agent stated is no sign-in's and is passed.
    ///
    /// # Errors
    /// The refusals of the reads, and the key service's when it cannot be reached; a token that does not hold is a finding, never a refusal.
    pub(crate) async fn tokens_rechecked(&self, opened: &Opened, record: &Record) -> Result<Vec<TokenFinding>, Refusal> {
        let acts = placed(record);
        let wall = opened.writer.wall();
        let walls = self.walls(&opened.environment);
        let mut findings = Vec::new();
        for usher in self.ushers_of(wall).await? {
            // The settings may have named another fact, or one where they name none now: each fact any of them named is read, once.
            let facts: BTreeSet<Uuid> = self.terms_kept(&usher).await?.iter().filter_map(|terms| terms.token_fact).collect();
            if facts.is_empty() {
                continue;
            }
            let agent = usher.ids.named(&KeyNamed::Agent);
            let keys = self.issuer_keys_kept(&usher).await?;
            let stated = Read::<FactRow<Marked>>::of()?.among(FactColumn::Attribute, facts.into_iter().map(Cell::Id).collect());
            let rows: Vec<FactRow<Marked>> = walls.select(&opened.writer, &stated).await?;
            for row in rows.iter().filter(|row| matches!(row.stance(), Stance::Assert)) {
                // An act no block seals is the re-run's to refuse (`Record::read`), so every act here has its place.
                let Some((sequence, header)) = acts.get(&row.tx()) else { continue };
                let signed = Read::<trigger::Row<'static, Marked>>::of()?.equals(store::trigger::Column::Id, Cell::Id(header.trigger()));
                let triggers: Vec<trigger::Row<'static, Marked>> = walls.select(&opened.writer, &signed).await?;
                if !triggers.iter().any(|trigger| trigger.claim().agent() == agent) {
                    continue;
                }
                let begun: Vec<KeyRow<Marked>> = walls.select(&opened.writer, &Read::<KeyRow<Marked>>::of()?.equals(KeyColumn::Tx, Cell::Id(row.tx()))).await?;
                if let Some(fault) = self.token_fault(wall, row, header.reason(), &begun, &keys).await? {
                    findings.push(TokenFinding { act: row.tx(), sequence: *sequence, fault });
                }
            }
        }
        findings.sort_by_key(TokenFinding::sequence);
        Ok(findings)
    }

    /// What is wrong with the token the row `row` of `wall` keeps, stated by an act of the reason `reason` that began the keys `begun`, under
    /// the issuers' keys `keys`: none when it holds, or when it was erased.
    async fn token_fault(&self, wall: Uuid, row: &FactRow<Marked>, reason: &str, begun: &[KeyRow<Marked>], keys: &[KeptKey]) -> Result<Option<TokenFault>, Refusal> {
        let sealed = match row.value().bytes_or(EngineRefusal::ValueSealFailed) {
            Ok(sealed) => sealed.to_vec(),
            Err(unsealed) => return Ok(Some(TokenFault::Unproven(unsealed.into()))),
        };
        let plain = match self.keys.open_value(wall, ValueId::fact(wall, row.tx(), row.unit(), row.attribute()), sealed).await {
            Ok(plain) => plain,
            Err(EngineRefusal::ValueErased) => return Ok(None),
            Err(unopened @ (EngineRefusal::ValueSealFailed | EngineRefusal::ValueKeyUnusable)) => return Ok(Some(TokenFault::Unproven(unopened.into()))),
            Err(unreached) => return Err(unreached.into()),
        };
        let stated = match plain.fact(&FactType::Text) {
            Ok(stated) => stated,
            Err(unread) => return Ok(Some(TokenFault::Unproven(unread.into()))),
        };
        let token = match stated.text_or(Refusal::TokenMalformed).and_then(IdToken::read) {
            Ok(token) => token,
            Err(unread) => return Ok(Some(TokenFault::Unproven(unread))),
        };
        // The act began one key, the device's; the token must have been asked for it.
        let [device] = begun else { return Ok(Some(TokenFault::Unproven(Refusal::TokenNonceWrong))) };
        let mut fault = Some(TokenFault::KeyMissing);
        for key in keys {
            if key.issuer() != token.issuer() || Step::Begins.under(key.key())? != reason {
                continue;
            }
            match key.rechecks(&token, &device.public().bytes()) {
                Ok(()) => return Ok(None),
                Err(refused) => fault = Some(TokenFault::Unproven(refused)),
            }
        }
        Ok(fault)
    }
}
