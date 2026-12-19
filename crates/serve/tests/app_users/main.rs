//! A product's own users signed in through a token key (ADR 0005:71; docs/defects.md row 128), each check named by the bar it holds, on
//! real databases and through the front's own door. A refusal stands beside the case that is let in, so none passes for another reason.
//! Tests use no assert macro (clippy.toml): each returns `Result<(), String>`.

mod scene;

use crate::scene::{PAGE, Scene, shown};
use action::operation::Operation;
use contract::wire::Asked;
use node::link::Named;
use serde_json::Value;
use std::collections::BTreeSet;
use std::sync::Arc;
use support::project::run;

/// The codes of the refusals these tests want.
const NOT_GRANTED: &str = "JG1032";
const GRANT_NOT_HELD: &str = "JG1037";
const NOT_YOURS: &str = "JG325";
const KEY_ENDED: &str = "JG409";
const KEY_UNKNOWN: &str = "JG1800";
const PAGE_MISSING: &str = "JG1801";
const PAGE_REFUSED: &str = "JG1802";
const KIND_UNFIT: &str = "JG1817";
const NOT_STANDING: &str = "JG1818";
const DEVICE_USED: &str = "JG1819";

/// How many sign-ins of one user are sent at once.
const AT_ONCE: usize = 20;

/// The developer opts in by their own acts: before them the token key signs nobody in, after them a user signs in and acts under their own
/// key and their role's grants, and an operation no role gives is refused.
#[test]
fn enforced_a_user_acts_under_their_own_key_and_their_roles_grants_alone() -> Result<(), String> {
    run(async {
        let scene = Scene::made().await?;
        let starts = scene.role(Operation::Start).await?;
        let made = scene.token_key(&[starts]).await?;
        let publishable = made.id("publishable")?;
        scene.signing_in(publishable, "alice", Some(PAGE), &[1; 32]).await?.refused(403, NOT_STANDING, "a sign-in before the developer's acts")?;
        scene.let_in(&made, &[starts]).await?;
        let alice = scene.signed_in(publishable, "alice").await?;
        let _started = scene.act(&alice.command("starts a unit of her own")?.starting(scene.customer()?)).await?.ok("an act her role grants")?;
        scene.act(&alice.command("states a fact of herself")?.changing(scene.changed(alice.agent())?)).await?.refused(409, NOT_GRANTED, "an act no role of hers grants")
    })
}

/// The page, the publishable id and the kind are each refused with their own code, and a sign-in that was refused leaves nothing: the same
/// user signs in after it as for the first time.
#[test]
fn enforced_a_sign_in_is_let_in_by_its_token_key_alone() -> Result<(), String> {
    run(async {
        let scene = Scene::made().await?;
        let starts = scene.role(Operation::Start).await?;
        let made = scene.token_key(&[starts]).await?;
        scene.let_in(&made, &[starts]).await?;
        let publishable = made.id("publishable")?;
        scene.signing_in(publishable, "alice", None, &[1; 32]).await?.refused(400, PAGE_MISSING, "no page")?;
        scene.signing_in(publishable, "alice", Some("https://other.example"), &[1; 32]).await?.refused(403, PAGE_REFUSED, "another page")?;
        scene.signing_in(base::id::issue(), "alice", Some(PAGE), &[1; 32]).await?.refused(404, KEY_UNKNOWN, "a publishable id of no token key")?;
        let _alice = scene.signed_in(publishable, "alice").await?;

        let mut unfit = scene.settings(&[starts])?;
        if let Value::Object(fields) = &mut unfit {
            let subject = fields.get("subjectFact").cloned().ok_or_else(|| String::from("no subjectFact"))?;
            let issuer = fields.insert(String::from("issuerFact"), subject).ok_or_else(|| String::from("no issuerFact"))?;
            let _subject = fields.insert(String::from("subjectFact"), issuer);
        }
        scene.asked(&scene.developer, Asked::TokenKeys, "POST", "token-keys", &unfit).await?.refused(400, KIND_UNFIT, "a subject stated by a fact that is not sensitive")
    })
}

/// A user who holds State changes their own units and no other user's.
#[test]
fn isolated_a_user_changes_no_unit_of_another() -> Result<(), String> {
    run(async {
        let scene = Scene::made().await?;
        let roles = [scene.role(Operation::Start).await?, scene.role(Operation::State).await?];
        let made = scene.token_key(&roles).await?;
        scene.let_in(&made, &roles).await?;
        let publishable = made.id("publishable")?;
        let (alice, bob) = (scene.signed_in(publishable, "alice").await?, scene.signed_in(publishable, "bob").await?);
        let hers = scene.customer()?;
        let unit = hers.unit();
        let _started = scene.act(&alice.command("starts her unit")?.starting(hers)).await?.ok("Alice's unit")?;
        let _changed = scene.act(&alice.command("changes her unit")?.changing(scene.changed(unit)?)).await?.ok("Alice changes her own unit")?;
        scene.act(&bob.command("changes Alice's unit")?.changing(scene.changed(unit)?)).await?.refused(409, NOT_YOURS, "Bob changes Alice's unit")
    })
}

/// Twenty first sign-ins of one user at once, each on a device of its own, leave one agent with twenty keys, and the issuer's two documents
/// are read once.
#[test]
fn concurrent_first_sign_ins_of_one_user_leave_one_agent() -> Result<(), String> {
    run(async {
        let scene = Arc::new(Scene::made().await?);
        let starts = scene.role(Operation::Start).await?;
        let made = scene.token_key(&[starts]).await?;
        scene.let_in(&made, &[starts]).await?;
        let publishable = made.id("publishable")?;
        let barrier = Arc::new(tokio::sync::Barrier::new(AT_ONCE));
        let mut signing = Vec::new();
        for _each in 0..AT_ONCE {
            let (scene, barrier) = (Arc::clone(&scene), Arc::clone(&barrier));
            signing.push(tokio::spawn(async move {
                let _together = barrier.wait().await;
                scene.signed_in(publishable, "alice").await
            }));
        }
        let mut agents = BTreeSet::new();
        for each in signing {
            let user = each.await.map_err(shown)??;
            let _works = scene.act(&user.command("starts a unit")?.starting(scene.customer()?)).await?.ok("each device signs")?;
            let _one = agents.insert(user.agent());
        }
        if agents.len() != 1 || scene.issuer.reads() != 2 {
            return Err(format!("want one agent and two documents read, got {agents:?} and {}", scene.issuer.reads()));
        }
        Ok(())
    })
}

/// A returning user is the same agent on a new device; a device that comes again keeps its key; a role the developer took back is not given
/// again by a sign-in; and an ended device key signs nobody in again.
#[test]
fn correct_a_returning_user_is_the_same_agent_with_what_the_developer_left_them() -> Result<(), String> {
    run(async {
        let scene = Scene::made().await?;
        let starts = scene.role(Operation::Start).await?;
        let made = scene.token_key(&[starts]).await?;
        scene.let_in(&made, &[starts]).await?;
        let publishable = made.id("publishable")?;
        let first = scene.signing_in(publishable, "alice", Some(PAGE), &[1; 32]).await?.ok("the first device")?;
        let again = scene.signing_in(publishable, "alice", Some(PAGE), &[1; 32]).await?.ok("the first device again")?;
        if first.body != again.body {
            return Err(format!("the same device: want {first:?}, got {again:?}"));
        }
        scene.signing_in(publishable, "bob", Some(PAGE), &[1; 32]).await?.refused(409, DEVICE_USED, "Bob on Alice's key")?;
        let agent = first.id("agent")?;
        let taken = scene.developer.command("takes the role back")?.leaving(&Named::Unit(agent), &Named::Node(starts));
        let _left = scene.act(&taken).await?.ok("the role taken back")?;
        let second = scene.signed_in(publishable, "alice").await?;
        if second.agent() != agent {
            return Err(format!("a second device: want the agent {agent}, got {}", second.agent()));
        }
        scene.act(&second.command("starts a unit")?.starting(scene.customer()?)).await?.refused(409, NOT_GRANTED, "an act under a role taken back")?;
        let _ended = scene.act(&scene.developer.command("ends the first device's key")?.ending_key(first.id("key")?)).await?.ok("the key ended")?;
        scene.signing_in(publishable, "alice", Some(PAGE), &[1; 32]).await?.refused(409, DEVICE_USED, "an ended device key")
    })
}

/// The token key gives no user a grant its own agent does not hold (ADR 0009), and once the developer ends its key it signs nobody in, while
/// a user who signed in before goes on.
#[test]
fn enforced_a_token_key_gives_no_role_wider_than_its_own_and_ends_by_the_developers_act() -> Result<(), String> {
    run(async {
        let scene = Scene::made().await?;
        let (starts, ends) = (scene.role(Operation::Start).await?, scene.role(Operation::End).await?);
        let wide = scene.token_key(&[starts, ends]).await?;
        scene.let_in(&wide, &[starts]).await?;
        scene.signing_in(wide.id("publishable")?, "alice", Some(PAGE), &[1; 32]).await?.refused(409, GRANT_NOT_HELD, "a role the token key's agent does not hold")?;

        let held = scene.token_key(&[starts]).await?;
        scene.let_in(&held, &[starts]).await?;
        let publishable = held.id("publishable")?;
        let bob = scene.signed_in(publishable, "bob").await?;
        let _ended = scene.act(&scene.developer.command("ends the token key's key")?.ending_key(held.id("key")?)).await?.ok("the key ended")?;
        scene.signing_in(publishable, "carol", Some(PAGE), &[2; 32]).await?.refused(403, NOT_STANDING, "a sign-in after the end")?;
        let _goes_on = scene.act(&bob.command("starts a unit")?.starting(scene.customer()?)).await?.ok("Bob after the end")?;
        let _bobs = scene.act(&scene.developer.command("ends Bob's key")?.ending_key(bob_key(&scene, &bob).await?)).await?.ok("Bob's key ended")?;
        scene.act(&bob.command("starts another unit")?.starting(scene.customer()?)).await?.refused(403, KEY_ENDED, "Bob under his ended key")
    })
}

/// The key `user` signs with, as the wall's own read of the agent's keys names it.
async fn bob_key(scene: &Scene, user: &scene::Actor) -> Result<base::id::Uuid, String> {
    let read = scene.asked(&scene.developer, Asked::AgentKeys, "GET", &format!("agents/{}/keys", user.agent()), &Value::Null).await?.ok("the agent's keys")?;
    let named = read.body.get("keys").and_then(Value::as_array).and_then(|keys| keys.first()).and_then(|key| key.get("key")).and_then(Value::as_str);
    base::id::parse(named.ok_or_else(|| format!("no key in {read:?}"))?).map_err(shown)
}

/// No answer shows a secret or a subject in the clear: the token key is shown by its public half, and a user's subject reads as ciphertext.
/// A user of the wall neither makes a token key nor reads the wall's.
#[test]
fn private_no_secret_and_no_subject_is_shown_and_a_user_reads_no_token_key() -> Result<(), String> {
    run(async {
        let scene = Scene::made().await?;
        let starts = scene.role(Operation::Start).await?;
        let made = scene.token_key(&[starts]).await?;
        scene.let_in(&made, &[starts]).await?;
        let alice = scene.signed_in(made.id("publishable")?, "alice@example.test").await?;
        let listed = scene.asked(&scene.developer, Asked::TokenKeys, "GET", "token-keys", &Value::Null).await?.ok("the token keys")?;
        let standing = listed.body.get("keys").and_then(Value::as_array).and_then(|keys| keys.first()).and_then(|key| key.get("standing")).and_then(Value::as_bool);
        if standing != Some(true) || listed.body.to_string().contains("secret") {
            return Err(format!("want one standing key and no secret, got {listed:?}"));
        }
        let facts = scene.facts(alice.agent()).await?;
        let clear = |words: &str| facts.iter().any(|fact| fact.windows(words.len()).any(|part| part == words.as_bytes()));
        if !clear("https://issuer.example") || clear("alice") {
            return Err(format!("want the issuer in the clear and the subject as ciphertext, got {facts:?}"));
        }
        scene.asked(&alice, Asked::TokenKeys, "GET", "token-keys", &Value::Null).await?.refused(403, NOT_GRANTED, "a user reads the token keys")?;
        scene.asked(&alice, Asked::TokenKeys, "POST", "token-keys", &scene.settings(&[starts])?).await?.refused(403, NOT_GRANTED, "a user makes a token key")
    })
}

/// A user whose role grants no read is told nothing of the whole wall and changes nothing that is the wall's own: every route that answers
/// for the wall asks for a read grant that reaches it (`Front::proven_whole`), where any grant once let a caller in. The developer, who
/// reads the wall, is answered by the same route.
#[test]
fn isolated_a_user_with_no_read_grant_is_told_nothing_of_the_whole_wall() -> Result<(), String> {
    run(async {
        let scene = Scene::made().await?;
        let starts = scene.role(Operation::Start).await?;
        let made = scene.token_key(&[starts]).await?;
        scene.let_in(&made, &[starts]).await?;
        let alice = scene.signed_in(made.id("publishable")?, "alice").await?;
        let _acts = scene.asked(&scene.developer, Asked::Acts, "GET", "acts", &Value::Null).await?.ok("the developer reads the wall's acts")?;
        for (asked, method, rest) in [
            (Asked::Acts, "GET", "acts"),
            (Asked::Acts, "GET", "acts/count"),
            (Asked::Acts, "GET", "deploys"),
            (Asked::Webhooks, "GET", "webhooks"),
            (Asked::Webhooks, "POST", "webhooks"),
            (Asked::ReadinessRuns, "GET", "readiness-runs"),
            (Asked::ReadinessRuns, "POST", "readiness-runs"),
            (Asked::Verify, "POST", "verify"),
            (Asked::Telemetry, "GET", "telemetry"),
            (Asked::Grants, "GET", "grants"),
        ] {
            scene.asked(&alice, asked, method, rest, &Value::Null).await?.refused(403, NOT_GRANTED, &format!("a user with no read grant: {method} {rest}"))?;
        }
        Ok(())
    })
}
