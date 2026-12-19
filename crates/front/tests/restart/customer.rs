//! A customer's live wall, founded through the front's routes by the customer's own first key, as tests/front.rs founds a client's wall, but
//! its Agent kind carries one attribute the customer chose, and a later act of the customer starts a unit stating a fact of it. A client's
//! body chooses its own attribute ids (crates/engine/src/body.rs), so the attribute may be any id, the platform wall's own among them.

use crate::harness::{Server, shown};
use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use engine::command::{Command, FactAsk, Founding, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use record::fact::Stance;
use serde_json::json;
use test_units::wall::{STATE, active, widest};
use trigger::claim::{Custom, Named, Signer};
use trigger::key::{KeyNamed, OriginKey};
use unit::access::Access;
use unit::agent::Agent;
use unit::records::{Sensitivity, Stateful};
use unit::shelf::{Shelf, Version};

/// The Agent kind of a customer's wall, stating its state and the attribute `chosen`.
fn kind(wall: Uuid, chosen: Uuid) -> Result<Version<Agent>, String> {
    let body = Agent::new(STATE, "active", Sensitivity::NotSensitive, Access::Open).map_err(shown)?.with(chosen, Sensitivity::Sensitive).map_err(shown)?;
    Ok(Shelf::<Agent>::of(wall).declared("Agent", body).map_err(shown)?.1)
}

/// A customer's wall and the keys that sign for it.
pub(crate) struct Customer {
    wall: Uuid,
    origin: Uuid,
    key: Uuid,
    agent: Uuid,
    action: Uuid,
}

/// The customer's key secret, which is also the value its sensitive fact states: the engine seals the fact under the customer's own wall
/// key, it opens, and its public half is a key row of the customer's wall, so every check a restart makes of a platform's secret holds.
const SECRET: [u8; 32] = [7_u8; 32];

impl Customer {
    /// The signer of one command of the customer's wall.
    fn signer(&self) -> Result<Signer, String> {
        let ids = |named: KeyNamed| match named {
            KeyNamed::Origin => self.origin,
            KeyNamed::Id => self.key,
            KeyNamed::Agent => self.agent,
        };
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => id::issue(),
            Named::Agent => self.agent,
            Named::Action => self.action,
        };
        Signer::new(OriginKey::new(ids, &SECRET).map_err(shown)?, named, Custom::Key(format!("key-{}", id::issue()))).map_err(shown)
    }

    /// A live wall issued by `server` and founded by the customer's key with an Agent kind that carries `chosen`.
    pub(crate) fn founded(server: &Server<'_>, chosen: Uuid) -> Result<Self, String> {
        let issued = server.platform("POST", "/v1/walls", Some(&json!({"environment": "live"})))?;
        let wall = id::parse(&issued.text("wall", "a wall issued")?).map_err(shown)?;
        let first = Starting::of_version(&kind(wall, chosen)?).map_err(shown)?;
        let customer = Self { wall, origin: id::issue(), key: id::issue(), agent: first.unit(), action: id::issue() };
        let state = FactDeclaration::parse(&STATE.to_string(), &widest(FactType::Text)).map_err(shown)?;
        let marker = FactDeclaration::parse(&chosen.to_string(), &widest(FactType::Bytes)).map_err(shown)?;
        let carried = Carried::declared(wall, &kind(wall, chosen)?, [&state, &marker]).map_err(shown)?;
        let mut founding = Founding::new(customer.signer()?, String::from("founds a customer's wall"), first, &carried).map_err(shown)?.declaring(state).declaring(marker);
        for operation in engine::grant::operations() {
            founding = founding.granting(operation);
        }
        let command = Command::try_from(founding).map_err(shown)?;
        let ids = |named: KeyNamed| match named {
            KeyNamed::Origin => customer.origin,
            KeyNamed::Id => customer.key,
            KeyNamed::Agent => customer.agent,
        };
        let public = OriginKey::new(ids, &SECRET).map_err(shown)?.public();
        let body = json!({
            "command": contract::wire::base64(&Command::encode(&command).map_err(shown)?),
            "key": {"origin": customer.origin.to_string(), "id": customer.key.to_string(), "agent": customer.agent.to_string(), "public": contract::wire::base64(&public.bytes())},
        });
        let founded = server.platform("POST", &format!("/v1/walls/{wall}/founding"), Some(&body))?;
        let _transaction = founded.applied("the customer's founding")?;
        Ok(customer)
    }

    /// A unit of the customer's Agent kind started stating a fact of `chosen`: the act's reply is read as applied.
    pub(crate) fn states(&self, server: &Server<'_>, chosen: Uuid) -> Result<(), String> {
        let starting = Starting::of_version(&kind(self.wall, chosen)?)
            .map_err(shown)?
            .stating(active()?)
            .stating(FactAsk::new(chosen, FactValue::bytes(SECRET).map_err(shown)?, Stance::Assert));
        let command = Command::new(self.signer()?, String::from("states a fact of the chosen attribute"), Vec::new()).map_err(shown)?.starting(starting);
        let sent = json!({"command": contract::wire::base64(&Command::encode(&command).map_err(shown)?)});
        let reply = server.send("POST", &format!("/v1/walls/{}/acts", self.wall), None, Some(&sent))?;
        let _transaction = reply.applied("the customer's act stating a fact of the platform's marker attribute")?;
        Ok(())
    }
}
