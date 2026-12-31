//! A new device of a user who holds a grant the token key's own agent does not hold (ADR 0009: "An agent may grant only what it holds";
//! docs/design.md 4.5; docs/defects.md row 128): the sign-in is refused with a code of its own, and is let in once the developer gives that
//! agent the grant or takes it back from the user. On real databases and through the front's own door. Each refusal stands beside the same
//! sign-in let in, so none passes for another reason. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

#[path = "app_users/scene.rs"]
mod scene;

use crate::scene::{PAGE, Scene};
use action::operation::Operation;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use contract::wire::Asked;
use engine::command::NewGrant;
use node::link::Named;
use serde_json::{Value, json};
use support::failure::Failure;
use support::project::run;
use trigger::key::OriginKey;

/// The refusal these tests want: the user holds a grant the token key's agent does not.
const DEVICE_GRANT_NOT_HELD: &str = "JG1820";

/// A user joined by the developer to a role the token key's agent lacks begins no new device: the refusal has its own code, class and next
/// step, the device that stands still signs in, and the refused device signs in, on the same key, once the agent holds the role.
#[test]
fn enforced_a_new_device_waits_until_the_token_keys_agent_holds_the_users_grant() -> Result<(), Failure> {
    run(async {
        let scene = Scene::made().await?;
        let (starts, ends) = (scene.role(Operation::Start).await?, scene.role(Operation::End).await?);
        let made = scene.token_key(&[starts]).await?;
        scene.let_in(&made, &[starts]).await?;
        let publishable = made.id("publishable")?;
        let first = scene.signing_in(publishable, "alice", Some(PAGE), &[1; 32]).await?.ok("the first device")?;
        let alice = first.id("agent")?;
        let wider = scene.developer.command("gives the user a role the token key's agent lacks")?.joining(&Named::Unit(alice), &Named::Node(ends));
        let _given = scene.act(&wider).await?.ok("the role given to the user")?;

        let facts = scene.facts(alice).await?;
        let refused = scene.signing_in(publishable, "alice", Some(PAGE), &[2; 32]).await?;
        refused.refused(409, DEVICE_GRANT_NOT_HELD, "a new device of a user with a wider grant")?;
        if refused.text("class")? != "refused" || !refused.text("next")?.contains("token key's agent") {
            return Err(Failure::unequal("the class and the next step", &("refused", "token key's agent"), &refused));
        }
        let kept = scene.facts(alice).await?;
        if kept != facts {
            return Err(Failure::unequal("the user's facts after a refused device", &facts, &kept));
        }
        let again = scene.signing_in(publishable, "alice", Some(PAGE), &[1; 32]).await?.ok("the device that stands")?;
        if again.body != first.body {
            return Err(Failure::unequal("the answer to the device that stands", &first, &again));
        }

        let agent = made.id("agent")?;
        let held = scene.developer.command("gives the token key's agent the role")?.joining(&Named::Unit(agent), &Named::Node(ends));
        let _held = scene.act(&held).await?.ok("the role given to the token key's agent")?;
        let second = scene.signing_in(publishable, "alice", Some(PAGE), &[2; 32]).await?.ok("the refused device, once the agent holds the role")?;
        if second.id("agent")? != alice || second.id("key")? == first.id("key")? {
            return Err(Failure::unequal("the second device, of the same agent under a key of its own", &alice, &second));
        }
        if scene.issuer.reads() != 2 {
            return Err(Failure::unequal("the count of the issuer's documents read", &2, &scene.issuer.reads()));
        }
        Ok(())
    })
}

/// A grant the developer creates for the user alone is held to the same limit: the user acts under it on the device they have, begins no
/// new one while they hold it, and begins one once the developer takes it back. Another user, with no such grant, is not held up.
#[test]
fn enforced_a_grant_created_for_the_user_alone_holds_back_their_new_device_only() -> Result<(), Failure> {
    run(async {
        let scene = Scene::made().await?;
        let starts = scene.role(Operation::Start).await?;
        let made = scene.token_key(&[starts]).await?;
        scene.let_in(&made, &[starts]).await?;
        let publishable = made.id("publishable")?;
        let alice = scene.signed_in(publishable, "alice").await?;
        let grant = NewGrant::new(Operation::State, &Named::Unit(alice.agent()));
        let _created = scene.act(&scene.developer.command("grants the user State")?.creating_grant(&grant)?).await?.ok("the grant created")?;

        let hers = scene.customer()?;
        let unit = hers.unit();
        let _started = scene.act(&alice.command("starts her unit")?.starting(hers)).await?.ok("her unit")?;
        let _changed = scene.act(&alice.command("changes her unit")?.changing(scene.changed(unit)?)).await?.ok("an act under the grant, on the device she has")?;
        scene.signing_in(publishable, "alice", Some(PAGE), &[3; 32]).await?.refused(409, DEVICE_GRANT_NOT_HELD, "her new device")?;
        let _bob = scene.signed_in(publishable, "bob").await?;

        // The wall holds two State nodes, the founding's and hers: hers is the one the read of what she was given names.
        let read = scene.asked(&scene.developer, Asked::AgentKeys, "GET", &format!("agents/{}/keys", alice.agent()), &Value::Null).await?.ok("what the user was given")?;
        let node = granted_node(&read.body, &Operation::State).ok_or_else(|| Failure::missing("State grant", &read))?;
        let taken = scene.developer.command("takes the grant back")?.leaving(&Named::Unit(alice.agent()), &Named::Node(base::id::parse(&node)?));
        let _left = scene.act(&taken).await?.ok("the grant taken back")?;
        let second = scene.signing_in(publishable, "alice", Some(PAGE), &[3; 32]).await?.ok("her new device, once the grant is taken back")?;
        if second.id("agent")? != alice.agent() {
            return Err(Failure::unequal("the agent of her new device", &alice.agent(), &second));
        }
        Ok(())
    })
}

/// The node of the grant of `operation` the agent's keys answer `body` lists as given to the agent.
fn granted_node(body: &Value, operation: &Operation) -> Option<String> {
    for grant in body.get("grants").and_then(Value::as_array)? {
        if grant.get("operation").and_then(Value::as_i64) == Some(operation.number()) {
            return grant.get("node").and_then(Value::as_str).map(String::from);
        }
    }
    None
}

/// A browser's page on an allowed origin reads the refusal cross-origin, its code included, so the app can tell its user what is missing.
#[test]
fn compatible_a_browser_page_reads_the_refusal_of_a_new_device() -> Result<(), Failure> {
    run(async {
        let scene = Scene::made().await?;
        let (starts, ends) = (scene.role(Operation::Start).await?, scene.role(Operation::End).await?);
        let made = scene.token_key(&[starts]).await?;
        scene.let_in(&made, &[starts]).await?;
        let publishable = made.id("publishable")?;
        let alice = scene.signed_in(publishable, "alice").await?;
        let wider = scene.developer.command("gives the user a role the token key's agent lacks")?.joining(&Named::Unit(alice.agent()), &Named::Node(ends));
        let _given = scene.act(&wider).await?.ok("the role given to the user")?;
        let public = OriginKey::public_of(&[4_u8; 32])?;
        let body = json!({"publishable": publishable.to_string(), "token": scene.issuer.token("alice", &public)?, "public": STANDARD.encode(public)});
        let (status, answer, headers) = scene.answered("POST", &scene.path("sign-in"), &[("origin", String::from(PAGE))], &body).await?;
        let allowed = headers.iter().any(|(name, value)| name == "access-control-allow-origin" && value == PAGE);
        if status != 409 || answer.get("code").and_then(Value::as_str) != Some(DEVICE_GRANT_NOT_HELD) || !allowed {
            return Err(Failure::unequal("the refusal, the page's origin with it", &(409, DEVICE_GRANT_NOT_HELD, PAGE), &(status, &answer, &headers)));
        }
        Ok(())
    })
}
