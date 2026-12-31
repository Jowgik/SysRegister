//! A typed command's begun node states a sensitive fact: its stored command row holds no plaintext of that fact, and its copy is
//! sealed under the node's own key (design.md section 10; ADR 0012).

use base::fact::FactValue;
use base::id;
use engine::command::{Changed, Command};
use engine::keys::{empty, KeyService, ValueId};
use engine::kind_rules::kinds::WallKinds;
use node::fact::Ask as NodeAsk;
use node::link::Beginning;
use record::start::Under;
use support::failure::Failure;
use trigger::claim::{Custom, Received};

const SECRET: &str = "erasure-keys-begun-secret-4d19a";

fn holds(held: &[u8], marker: &str) -> bool {
    held.windows(marker.len()).any(|window| window == marker.as_bytes())
}

#[test]
fn private_a_typed_command_seals_a_begun_nodes_sensitive_fact_under_its_nodes_key() -> Result<(), Failure> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(async {
        let wall = id::issue();
        let keys = empty();
        let _service: &dyn KeyService = keys.as_ref();
        let _key = keys.found(wall).await?;
        let wrap = keys.wrap_key(wall).await?;
        let (secret, member) = (id::issue(), id::issue());
        let received = Received::restored(wall, move |_named| wall, [0_u8; 32], Custom::claimed(id::issue()), id::issue(), &[0_u8; 64])?;
        let command = Command::new(received, "begins a node", Vec::new())?;
        let node = Beginning::restored(
            wall,
            command.transaction(),
            0,
            node::member::Member::Record(member),
            &[],
            vec![NodeAsk::Fact { attribute: secret, value: FactValue::text(SECRET)? }],
            Under::of("group", 1)?,
        )?;
        let node_id = node.id();
        let command = command.beginning(node);
        let sensitive = std::collections::BTreeSet::from([secret]);
        let kinds = WallKinds::of(wall);
        let marks = engine::command::bytes::Marks::stating(sensitive, &kinds);
        let stored = command.encode_sealed(&wrap, &marks)?;
        if holds(&stored, SECRET) {
            return Err(Failure::standing("sensitive values held as plaintext by the stored command row of a begun node", &[SECRET]));
        }
        let wanted = ValueId::node(wall, command.transaction(), node_id, secret);
        let owned = keys.owned(wall, node_id, secret).await?;
        if !owned.contains(&wanted) {
            return Err(Failure::unequal("the begun node fact's key among those its node owns", &wanted, &owned));
        }
        let back = Command::decode(&stored)?;
        let changed = Changed::Node(node_id).value_id(wall, command.transaction(), secret);
        if changed != wanted {
            return Err(Failure::unequal("the node value identity of the begun fact", &wanted, &changed));
        }
        let _round = Command::encode(&back)?;
        Ok(())
    })
}
