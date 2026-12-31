//! A sensitive fact of an act's trigger, action or transaction has no sealed fact row of its own; its command copy is sealed under
//! the wall owner and the fact's attribute, so the erasure owner scan names it (design.md section 10; ADR 0012; row 119).

use base::fact::FactValue;
use base::id;
use engine::command::{ActFact, Command};
use engine::keys::{empty, KeyService, ValueId};
use engine::kind_rules::kinds::WallKinds;
use support::failure::Failure;
use trigger::claim::{Custom, Received};

const SECRET: &str = "erasure-keys-act-fact-secret-c627e";

fn holds(held: &[u8], marker: &str) -> bool {
    held.windows(marker.len()).any(|window| window == marker.as_bytes())
}

#[test]
fn private_act_fact_copies_are_sealed_under_the_wall_owner_and_attribute_and_the_erasure_scan_names_them() -> Result<(), Failure> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(async {
        let wall = id::issue();
        let keys = empty();
        let _service: &dyn KeyService = keys.as_ref();
        let _key = keys.found(wall).await?;
        let wrap = keys.wrap_key(wall).await?;
        let attribute = id::issue();
        let received = Received::restored(wall, move |_named| wall, [0_u8; 32], Custom::claimed(id::issue()), id::issue(), &[0_u8; 64])?;
        let secret = FactValue::text(SECRET)?;
        let command = Command::new(received, "states a sensitive act fact", Vec::new())?
            .trigger_stating(ActFact::new(attribute, secret.clone()))
            .action_stating(ActFact::new(attribute, secret.clone()))
            .transaction_stating(ActFact::new(attribute, secret));
        let sensitive = std::collections::BTreeSet::from([attribute]);
        let kinds = WallKinds::of(wall);
        let marks = engine::command::bytes::Marks::stating(sensitive, &kinds);
        let stored = command.encode_sealed(&wrap, &marks)?;
        if holds(&stored, SECRET) {
            return Err(Failure::standing("sensitive act facts held as plaintext by the stored command row", &[SECRET]));
        }
        let wanted = ValueId::command_fact(wall, command.transaction(), attribute);
        let owned = keys.owned(wall, wall, attribute).await?;
        if !owned.contains(&wanted) {
            return Err(Failure::unequal("the act fact's key among those the wall owns for its attribute", &wanted, &owned));
        }
        Ok(())
    })
}
