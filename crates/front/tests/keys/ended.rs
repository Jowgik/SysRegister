//! Keys that stand and keys that end: the key each wall was founded with stands as the engine's kept key, and a wrong, unknown or ended
//! developer's key is refused with its code.

use crate::harness::{Developer, Server, Where, now, place_read};
use crate::product::{Product, SECOND_FACTOR, ordered, passed_now};
use base::id::{self, Uuid};
use engine::command::{Command, Starting};
use contract::founding::Founder;
use serve::keys::Secret;
use contract::state::State;
use contract::wire::Environment;
use support::failure::Failure;

/// The trigger unit's code of a key the keys do not hold.
const KEY_UNKNOWN: &str = "JG405";

/// The trigger unit's code of a key that ended.
const KEY_ENDED: &str = "JG409";

/// The trigger unit's code of a signature the key's bytes do not give.
const PROOF_DOES_NOT_MATCH: &str = "JG411";

/// Each of the three walls of a product holds the developer's keys that were begun on it and exactly two more keys, and both stand: the
/// one it was founded with, the engine's kept key, with which a signed-in owner's new key is begun and an old one ended (ADR 0005
/// section 4; founder, 2026-12-03: "yes, do it like supabase and follow the list"), and the platform administration agent's (design.md
/// section 8). The keys a writer proves an act against hold them and the developer's keys as current. Their secrets are in no answer, so
/// the key set the writer proves against is where their standing is read.
#[test]
fn correct_the_kept_key_of_each_wall_stands_beside_the_developers() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Product::keyed(&server, &["sandbox", "production"])?;
    let (sandbox_wall, live_wall) = (made.sandbox(&server)?, made.live(&server)?);
    let (sandbox, production) = (Secret::parse(&made.secret("sandbox")?)?, Secret::parse(&made.secret("production")?)?);
    let at = now()?;
    // The project holds both of the developer's keys, the sandbox wall its own, the live wall its own.
    for (what, wall, environment, own) in [
        ("the project wall", made.project, Environment::Live, vec![sandbox.key(), production.key()]),
        ("the sandbox wall", sandbox_wall, Environment::Sandbox, vec![sandbox.key()]),
        ("the live wall", live_wall, Environment::Live, vec![production.key()]),
    ] {
        let rows = server.rows(wall, &environment)?;
        let kept: Vec<Uuid> = rows.begun.iter().copied().filter(|begun| !own.contains(begun)).collect();
        let [keeper, administration] = kept.as_slice() else {
            return Err(Failure::missing("two keys beside the developer's", &(&kept, &rows.begun)).within(what));
        };
        for engines in [keeper, administration] {
            match rows.set.named(*engines)?.valid_at(at) {
                Ok(()) => {}
                Err(refusal) if refusal.code() == KEY_ENDED => return Err(Failure::unequal("the kept key", "standing", "ended").within(what)),
                Err(other) => return Err(Failure::from(other).within("the kept key standing").within(what)),
            }
        }
        for key in &own {
            rows.set.named(*key)?.valid_at(at).map_err(|refusal| Failure::from(refusal).within("the developer's key current").within(what))?;
        }
        let want = own.len().checked_add(2).ok_or_else(|| Failure::overflow("a count of keys"))?;
        if rows.begun.len() != want {
            return Err(Failure::unequal("the number of keys begun", &want, &rows.begun).within(what));
        }
    }
    Ok(())
}

/// A key signed with the wrong secret under the right ids is refused as no match of its signature (JG411), and a key the front never
/// placed is refused as unknown (JG405): the place read proves the key it names, no other.
#[test]
fn correct_a_wrong_or_unknown_key_is_refused() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Product::keyed(&server, &["sandbox", "production"])?;
    let real =Secret::parse(&made.secret("sandbox")?)?;
    let drawn = contract::secret::drawn;
    let wrong = Secret::of(drawn()?, real.wall(), real.origin(), real.key());
    place_read(&server, &real, &wrong)?.refused(403, PROOF_DOES_NOT_MATCH, "a place read signed by the wrong secret")?;
    let unknown = Secret::of(drawn()?, real.wall(), real.origin(), id::issue());
    place_read(&server, &unknown, &unknown)?.refused(403, KEY_UNKNOWN, "a place read of a key the front never placed")?;
    // The right secret still reads: the refusals ended nothing.
    let _placed = place_read(&server, &real, &real)?.text("key", "the right secret's place")?;
    Ok(())
}

/// A key the developer ends is refused at once with its code (JG409), on the wall it ended on and on the place route: the developer's
/// admin key ends the read-write Sandbox key on the sandbox wall, and an act signed by it there is refused; then it ends it on the
/// project wall, and its place read is refused. A read-write key ends no key: `EndKey` is the admin role's (design.md section 8).
#[test]
fn correct_an_ended_key_is_refused_by_its_code() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Product::keyed(&server, &["sandbox", "production"])?;
    let _sandbox_wall = made.sandbox(&server)?;
    let text = made.secret("sandbox")?;
    let secret = Secret::parse(&text)?;
    let developer = Developer::of(&server, &text)?;
    let keys = ordered(&server, made.id, made.started.developer, &["sandbox"], "admin")?;
    let admin = Developer::of(&server, keys.pointer("/sandbox/secret").and_then(serde_json::Value::as_str).ok_or_else(|| Failure::missing("secret of the admin key", &made.id))?)?;
    let ends = |at: &Where| -> Result<Command, Failure> { Ok(Command::new(admin.signer(at)?,String::from("ends a key"), Vec::new())?.ending_key(developer.key())) };
    let starting = || -> Result<Command, Failure> {
        let start = Starting::of_version(&Founder::agent_kind(made.project)?)?.stating(State::Active.stated()?);
        Ok(Command::new(developer.signer(&developer.wall()?)?, String::from("starts a unit"), Vec::new())?.starting(start))
    };
    let _live_act = Developer::act(&server, &developer.wall()?, &starting()?)?.applied("an act before the key ends")?;
    let _ended = Developer::act(&server, &admin.wall()?, &ends(&admin.wall()?)?)?.applied("the admin key ends the key on the sandbox wall")?;
    Developer::act(&server, &developer.wall()?, &starting()?)?.refused(403, KEY_ENDED, "an act signed by the ended key on the sandbox wall")?;
    let _holds = place_read(&server, &secret, &secret)?.text("key", "the key's place while it holds on the project wall")?;
    // The project wall is a live wall: a key's end there needs no second factor (ADR 0005 section 2; founder, 2026-11-27).
    // A factor the portal signed for another wall is still refused, by its proof and not for want of a factor.
    let forged = Developer::act_factored(&server, &admin.project, &ends(&admin.project)?,&passed_now(&server, id::issue())?)?;
    forged.refused(403, PROOF_DOES_NOT_MATCH, "the key's end on the project wall with a factor signed for another wall")?;
    if forged.body.get("code").and_then(serde_json::Value::as_str) == Some(SECOND_FACTOR) {
        return Err(Failure::unequal("a refusal for a second factor", "none", &forged));
    }
    let _ended_on_project = Developer::act(&server, &admin.project, &ends(&admin.project)?)?.applied("the admin key ends the key on the project wall with no second factor")?;
    place_read(&server, &secret, &secret)?.refused(403, KEY_ENDED, "the place read of the ended key")
}
