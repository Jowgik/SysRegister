//! Typed effect routes: reserve, confirm, release and reconcile under one stable operation key.

use crate::route::{Sent, body};
use crate::{Front, Reply};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::Kind;
use contract::wire_types;
use engine::effect::{EffectAct, EffectAnswer};
use serde_json::json;
use trigger::claim::{OperationKey, Received};

wire_types! {
    /// The body of an effect route: the stable operation key text.
    EffectBody {
        key: String => Kind::Text("the stable operation key text, 1 to 255 bytes, tied to the operation identity"),
    }

    /// What an effect or outbox act answers.
    EffectAnswerBody {
        key: String => Kind::Text("the stable operation key text"),
        state: Option<String> => Kind::OptionalText("the effect state: reserved, applied, unknown, reconciled or declined; null before a reserve"),
        permit: Option<String> => Kind::OptionalId("the single-use applied permit issued by confirm, when one was issued"),
        permit_consumed as "permitConsumed": bool => Kind::Flag("true when the applied permit was consumed"),
        outbox_state as "outboxState": Option<String> => Kind::OptionalText("the outbox state: pending, claimed, delivered, unknown, reconciled or declined; null before an enqueue"),
        outbox_owner as "outboxOwner": Option<String> => Kind::OptionalId("the agent that holds the outbox claim, when one stands"),
        outbox_claimed_until as "outboxClaimedUntil": Option<i64> => Kind::OptionalInteger("microseconds, when the outbox claim ends, when one stands"),
        at: i64 => Kind::Integer("microseconds, the writer's time of the act"),
    }
}

/// Which typed effect act a route carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EffectRoute {
    /// Reserve an effect.
    Reserve,
    /// Confirm an effect.
    Confirm,
    /// Release an effect.
    Release,
    /// Reconcile an unknown effect.
    Reconcile,
}

impl EffectAnswerBody {
    /// The answer of `answer`, with its states as their wire words.
    pub(crate) fn of(answer: &EffectAnswer) -> Self {
        Self {
            key: answer.key().text().to_owned(),
            state: answer.state().map(|state| String::from(state.word())),
            permit: answer.permit().map(|permit| permit.to_string()),
            permit_consumed: answer.permit_consumed(),
            outbox_state: answer.outbox().map(|row| String::from(row.state().word())),
            outbox_owner: answer.outbox().and_then(contract::effect::OutboxAnswer::owner).map(|owner| owner.to_string()),
            outbox_claimed_until: answer.outbox().and_then(contract::effect::OutboxAnswer::claimed_until),
            at: answer.at(),
        }
    }
}

impl Front {
    /// `POST /v1/products/{product}/walls/{wall}/effects/reserve|confirm|release|reconcile`: one typed effect act applied
    /// through the wall writer's one path under the stable operation key the body names, proven by a key of the wall.
    pub(crate) async fn effect(&self, wall: Uuid, action: EffectRoute, received: &Received, body: &Sent<body::EffectReserve>) -> Result<Reply, Refusal> {
        let opened = self.opened(wall).await?;
        let _proven = self.proven_whole(&opened, received).await?;
        let asked = body.read()?;
        let key = OperationKey::new(wall, &asked.key).map_err(Refusal::from)?;
        let agent = received.claim().agent();
        let act = match action {
            EffectRoute::Reserve => EffectAct::Reserve { key, agent },
            EffectRoute::Confirm => EffectAct::Confirm { key, agent },
            EffectRoute::Release => EffectAct::Release { key, agent },
            EffectRoute::Reconcile => EffectAct::Reconcile { key, agent },
        };
        let answer = opened.writer.effect(act).await.map_err(Refusal::from)?;
        Ok(Reply::ok(json!(EffectAnswerBody::of(&answer))))
    }
}
