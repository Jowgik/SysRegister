//! The start of a user's agent.

use super::usher::Usher;
use crate::reading::engine_rule;
use crate::token::SignedIn;
use crate::{Front, Opened};
use base::fact::FactValue;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::command::{FactAsk, Starting};
use engine::kind_rules::kinds::{Held, HeldState};
use engine::read::Read;
use record::fact::Stance;
use record::start::Start;
use store::record::start::StartColumn;
use store::stored::Cell;

impl Front {
    /// The `agent` of the user `signed` standing on the wall `opened`, started by `usher` when it was not: under the token key's kind,
    /// stating the issuer and the subject, which the engine seals as the kind marks it. Two first sign-ins at once name one id, so the
    /// writer refuses the second start, and the agent the first one started is the user's.
    ///
    /// # Errors
    /// `TokenKeyKindUnfit` when the kind is no longer in force; the refusal of the start when no agent stands after it.
    pub(super) async fn user_started(&self, opened: &Opened, usher: &Usher, agent: Uuid, signed: &SignedIn) -> Result<(), Refusal> {
        if self.user_stands(opened, agent).await? {
            return Ok(());
        }
        let kinds = self.carriages(opened).await?.in_force(opened.writer.wall())?;
        let held = kinds.in_force(&usher.terms.settings.kind).ok_or(Refusal::TokenKeyKindUnfit)?;
        let Held::Agent(version) = held else { return Err(Refusal::TokenKeyKindUnfit) };
        let (state, first) = held.start().map_err(engine_rule)?;
        let starting = Starting::of_version_as(version, agent)?
            .stating(FactAsk::new(state, FactValue::text(first)?, Stance::Assert))
            .stating(FactAsk::new(usher.terms.issuer_fact, FactValue::text(signed.issuer())?, Stance::Assert))
            .stating(FactAsk::new(usher.terms.subject_fact, FactValue::text(signed.subject())?, Stance::Assert));
        match Refusal::applied(&opened.writer.apply(usher.starts(starting, signed)?).await?) {
            Ok(_transaction) => Ok(()),
            Err(refused) => {
                if self.user_stands(opened, agent).await? { Ok(()) } else { Err(refused) }
            }
        }
    }

    /// Whether the wall `opened` holds the start of `user`.
    async fn user_stands(&self, opened: &Opened, user: Uuid) -> Result<bool, Refusal> {
        let starts: Vec<Start<Marked>> = self.walls(&opened.environment).select(&opened.writer, &Read::<Start<Marked>>::of()?.equals(StartColumn::Unit, Cell::Id(user))).await?;
        Ok(!starts.is_empty())
    }
}
