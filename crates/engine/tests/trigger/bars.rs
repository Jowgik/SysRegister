//! The trigger unit against the bars that need no database (ADR 0002, rule 1: every transaction has a trigger, and a
//! trigger carries the proof of its origin). Each check names its bar and asserts the exact refusal beside a good case,
//! so a refusal cannot pass for the wrong reason. Written before the code; no check is changed to pass.

use support::CausedBy as _;
use support::Receives as _;
use store::stored::{Lends, Reads};
use sea_query::PostgresQueryBuilder;
use base::codec::{Part, Put};
use record::start::Pinned;
use trigger::claim::{Claim, Custom, Named, Received};
use trigger::key::{self, HeldKey, KeyEnd, KeyNamed, KeySet, OriginKey};
use trigger::refusal::Refusal;
use trigger::{Proven, Row as StoredRow, Trigger};
use store::trigger::Column;
use base::id::{self, Uuid};
use base::leaf::{Domain, Field};
use base::refusal::Refusal as UnitRefusal;
use store::stored::{Cell, Kind};
pub(crate) use fixture::shared::{at};
use support::row::{good, want, want_coded, Row, Strict};

fn set(wall: Uuid, keys: Vec<HeldKey>) -> Result<KeySet, String> {
    good("a key set", fixture::keys::keys(wall, &keys))
}

/// The public key of an origin's key as the record holds it: valid from time 10 until `end`.
fn held_from(key: &OriginKey, end: KeyEnd) -> Result<HeldKey, String> {
    good("a held key", HeldKey::new(key.public(), at(10)?, end))
}

fn secret(byte: u8) -> [u8; 32] {
    [byte; 32]
}

fn built(wall: Uuid, id: Uuid, origin: Uuid, agent: Uuid, action: Uuid, payload: [u8; 32], custom: Option<&str>) -> Result<Claim, String> {
    let key = good("the origin's key", OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => agent }, &secret(1)))?;
    let named = |name: Named| match name {
        Named::Wall => wall,
        Named::Id => id,
        Named::Agent => agent,
        Named::Action => action,
    };
    good("a claim", Claim::new(&key, named, payload, trigger::claim::Custom::stored(custom)))
}

fn payload(text: &str) -> Result<[u8; 32], String> {
    Domain::Action.leaf(&[Field::Text(text.into())]).map_err(|r| format!("a payload leaf refused: {r:?}"))
}

/// One origin with one key, open from time 10, and a claim it can sign.
struct Setup {
    tx: Uuid,
    wall: Uuid,
    origin: Uuid,
    key_id: Uuid,
    agent: Uuid,
    action: Uuid,
    id: Uuid,
}

impl Setup {
    fn new() -> Self {
        Self {
            tx: id::issue(),
            wall: id::issue(),
            origin: id::issue(),
            key_id: id::issue(),
            agent: id::issue(),
            action: id::issue(),
            id: id::issue(),
        }
    }

    fn key(&self, byte: u8) -> Result<OriginKey, String> {
        good("a key", OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key_id, KeyNamed::Agent => self.agent }, &secret(byte)))
    }

    /// The public key of `key(byte)` as the record would hold it: valid from time 10 until `end`.
    fn held(&self, byte: u8, end: KeyEnd) -> Result<HeldKey, String> {
        held_from(&self.key(byte)?, end)
    }

    fn claim_result(&self, payload: [u8; 32], custom: Option<&str>) -> Result<Claim, Refusal> {
        let key = OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => self.key_id, KeyNamed::Agent => self.agent }, &secret(7))?;
        Claim::new(&key, |name| match name { Named::Wall => self.wall, Named::Id => self.id, Named::Agent => self.agent, Named::Action => self.action }, payload, trigger::claim::Custom::stored(custom))
    }

    fn claim(&self, custom: Option<&str>) -> Result<Claim, String> {
        built(self.wall, self.id, self.origin, self.agent, self.action, payload("pay 5")?, custom)
    }

    fn signed(&self, byte: u8) -> Result<Received, String> {
        good("signing", self.claim(None)?.sign(&self.key(byte)?))
    }
}

#[test]
fn correct_a_trigger_signed_by_its_origin_is_proven_at_a_time_its_key_is_valid() -> Result<(), String> {
    let s = Setup::new();
    let proven = good("a good proof", s.signed(7)?.verify(&set(s.wall, vec![s.held(7, KeyEnd::Open)?])?, at(10)?, base::fact::Facts::None))?;
    if proven.wall() != s.wall || proven.id() != s.id || proven.origin() != s.origin {
        return Err(String::from("the proven trigger names other wall, id or origin than the claim"));
    }
    if proven.agent() != s.agent || proven.action() != s.action || *proven.custom() != trigger::claim::Custom::Absent {
        return Err(String::from("the proven trigger names other agent, action or custom key than the claim"));
    }
    if proven.time() != at(10)? {
        return Err(String::from("the proven trigger holds another time than the one it was proven at"));
    }
    let later = good("a later proof", s.signed(7)?.verify(&set(s.wall, vec![s.held(7, KeyEnd::Open)?])?, at(11)?, base::fact::Facts::None))?;
    if later.time() != at(11)? || later.time() == proven.time() {
        return Err(String::from("a trigger proven at another time kept the first time: its time is the system's, set at the proof"));
    }
    Ok(())
}

#[test]
fn enforced_a_proof_under_the_wrong_key_is_refused() -> Result<(), String> {
    let s = Setup::new();
    let received = s.signed(7)?;
    want("same key id, another secret", received.verify(&set(s.wall, vec![s.held(8, KeyEnd::Open)?])?, at(20)?, base::fact::Facts::None), Refusal::ProofDoesNotMatch)
}

#[test]
fn enforced_a_key_that_ended_proves_nothing_and_the_end_is_the_first_time_it_is_not_valid() -> Result<(), String> {
    let s = Setup::new();
    let ending = || s.held(7, KeyEnd::Ended(at(100)?));
    good("the last valid time", s.signed(7)?.verify(&set(s.wall, vec![ending()?])?, at(99)?, base::fact::Facts::None)).map(|_ok| ())?;
    want("the end itself", s.signed(7)?.verify(&set(s.wall, vec![ending()?])?, at(100)?, base::fact::Facts::None), Refusal::KeyEnded)?;
    want("long after", s.signed(7)?.verify(&set(s.wall, vec![ending()?])?, at(5_000)?, base::fact::Facts::None), Refusal::KeyEnded)?;
    want("before the start", s.signed(7)?.verify(&set(s.wall, vec![ending()?])?, at(9)?, base::fact::Facts::None), Refusal::KeyNotYetValid)?;
    good("the start itself", s.signed(7)?.verify(&set(s.wall, vec![ending()?])?, at(10)?, base::fact::Facts::None)).map(|_ok| ())
}

#[test]
fn enforced_a_key_must_end_after_it_starts() -> Result<(), String> {
    let s = Setup::new();
    want("ends at its start", HeldKey::new(s.key(7)?.public(), at(10)?, KeyEnd::Ended(at(10)?)), Refusal::KeyEndsBeforeStart)?;
    want("ends before its start", HeldKey::new(s.key(7)?.public(), at(10)?, KeyEnd::Ended(at(9)?)), Refusal::KeyEndsBeforeStart)?;
    good("ends after its start", HeldKey::new(s.key(7)?.public(), at(10)?, KeyEnd::Ended(at(11)?))).map(|_ok| ())
}

#[test]
fn correct_a_held_key_is_the_same_key_as_another_by_its_id_alone() -> Result<(), String> {
    let s = Setup::new();
    let open = s.held(7, KeyEnd::Open)?;
    let ending = s.held(8, KeyEnd::Ended(at(100)?))?;
    if open != ending || open.cmp(&ending) != std::cmp::Ordering::Equal {
        return Err(String::from("two keys of one id, another secret and validity, are not the same key"));
    }
    let other = held_from(&built_key(s.origin, s.agent)?, KeyEnd::Open)?;
    if open == other || open.cmp(&other) == std::cmp::Ordering::Equal {
        return Err(String::from("keys of two ids are the same key"));
    }
    good("two keys of two ids", fixture::keys::keys(s.wall, &[s.held(7, KeyEnd::Open)?, other])).map(|_set| ())?;
    want("two keys of one id", fixture::keys::keys(s.wall, &[open, ending]), Refusal::KeyIdAmbiguous)
}

/// A key of `origin` and `agent` under an id of its own.
fn built_key(origin: Uuid, agent: Uuid) -> Result<OriginKey, String> {
    good("a key", OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => agent }, &secret(9)))
}

#[test]
fn enforced_a_changed_field_is_refused_for_every_field() -> Result<(), String> {
    let s = Setup::new();
    let keys = set(s.wall, vec![s.held(7, KeyEnd::Open)?])?;
    let original = s.signed(7)?;
    let proof = original.proof().clone();
    let with = |claim: Claim| claim.received(proof.key(), proof.signature());
    let now = at(20)?;
    let other_id = || id::issue();
    let changed = [
        (
            "wall",
            built(other_id(), s.id, s.origin, s.agent, s.action, payload("pay 5")?, None)?,
        ),
        ("id", built(s.wall, other_id(), s.origin, s.agent, s.action, payload("pay 5")?, None)?),
        ("origin", built(s.wall, s.id, other_id(), s.agent, s.action, payload("pay 5")?, None)?),
        ("action", built(s.wall, s.id, s.origin, s.agent, other_id(), payload("pay 5")?, None)?),
        ("payload", built(s.wall, s.id, s.origin, s.agent, s.action, payload("pay 6")?, None)?),
        (
            "custom key",
            built(s.wall, s.id, s.origin, s.agent, s.action, payload("pay 5")?, Some("order-1"))?,
        ),
    ];
    for (name, claim) in changed {
        let refusal = if name == "origin" { Refusal::KeyOfAnotherOrigin } else { Refusal::ProofDoesNotMatch };
        want(name, with(claim).and_then(|received| received.verify(&keys, now, base::fact::Facts::None)), refusal)?;
    }
    good("the unchanged claim", with(s.claim(None)?).and_then(|received| received.verify(&keys, now, base::fact::Facts::None))).map(|_ok| ())
}

#[test]
fn enforced_a_swapped_agent_is_refused() -> Result<(), String> {
    let s = Setup::new();
    let keys = set(s.wall, vec![s.held(7, KeyEnd::Open)?])?;
    let proof = s.signed(7)?.proof().clone();
    let swapped = built(s.wall, s.id, s.origin, id::issue(), s.action, payload("pay 5")?, None)?;
    let now = at(20)?;
    want(
        "a valid proof, another agent",
        swapped.received(proof.key(), proof.signature()).and_then(|received| received.verify(&keys, now, base::fact::Facts::None)),
        Refusal::AgentOfAnotherKey,
    )
}

#[test]
fn enforced_the_key_a_proof_names_must_be_one_of_the_origins_and_found_once() -> Result<(), String> {
    let s = Setup::new();
    let received = || s.signed(7);
    want("no keys", received()?.verify(&set(s.wall, Vec::new())?, at(20)?, base::fact::Facts::None), Refusal::KeyUnknown)?;
    let elsewhere = good("a key", OriginKey::new(|named| match named { KeyNamed::Origin => id::issue(), KeyNamed::Id => s.key_id, KeyNamed::Agent => s.agent }, &secret(7)))?;
    want("a key of another origin", received()?.verify(&set(s.wall, vec![held_from(&elsewhere, KeyEnd::Open)?])?, at(20)?, base::fact::Facts::None), Refusal::KeyOfAnotherOrigin)?;
    want("one id held twice", fixture::keys::keys(s.wall, &[s.held(7, KeyEnd::Open)?, s.held(7, KeyEnd::Open)?]), Refusal::KeyIdAmbiguous)?;
    let another_id = good("a key", OriginKey::new(|named| match named { KeyNamed::Origin => s.origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => s.agent }, &secret(7)))?;
    want("only another key id", received()?.verify(&set(s.wall, vec![held_from(&another_id, KeyEnd::Open)?])?, at(20)?, base::fact::Facts::None), Refusal::KeyUnknown)
}

#[test]
fn enforced_a_proof_naming_a_key_id_the_set_does_not_hold_is_refused_though_its_secret_is_held() -> Result<(), String> {
    let s = Setup::new();
    let held = s.key(7)?;
    let named = id::issue();
    let relabelled = good("a key", OriginKey::new(|name| match name { KeyNamed::Origin => s.origin, KeyNamed::Id => named, KeyNamed::Agent => s.agent }, &secret(7)))?;
    let received = good("signing", s.claim(None)?.sign(&relabelled))?;
    if received.proof().key() != named {
        return Err(String::from("the proof names another key id than the key that signed it"));
    }
    want("a proof naming an id held by no key of the set", received.verify(&set(s.wall, vec![held_from(&held, KeyEnd::Open)?])?, at(20)?, base::fact::Facts::None), Refusal::KeyUnknown)
}

#[test]
fn enforced_a_claim_proven_for_another_wall_than_the_one_it_signed_is_refused() -> Result<(), String> {
    let s = Setup::new();
    let keys = set(s.wall, vec![s.held(7, KeyEnd::Open)?])?;
    want("a valid proof of another wall", s.signed(7)?.verify(&set(id::issue(), vec![s.held(7, KeyEnd::Open)?])?, at(20)?, base::fact::Facts::None), Refusal::ClaimOfAnotherWall)?;
    let proven = good("a valid proof of its own wall", s.signed(7)?.verify(&keys, at(20)?, base::fact::Facts::None))?;
    if proven.wall() == s.wall { Ok(()) } else { Err(String::from("a proven claim names another wall than the writer's")) }
}

#[test]
fn correct_a_trigger_asks_as_a_claim_of_the_same_payload_agent_and_action_and_not_as_another() -> Result<(), String> {
    let s = Setup::new();
    let keys = set(s.wall, vec![s.held(7, KeyEnd::Open)?])?;
    let held = proven(&s, Some("order-1"))?;
    let again = good("the same ask", s.signed(7)?.verify(&keys, at(30)?, base::fact::Facts::None))?;
    if !held.asks_as(&again) {
        return Err(String::from("a trigger does not ask as the same claim proven again"));
    }
    // A claim is signed by a key that names the claim's own agent (design.md E1), so each case is proven by that key.
    let proof = |claim: Claim, agent: Uuid| -> Result<Proven, String> {
        let key = good("a key", OriginKey::new(|named| match named { KeyNamed::Origin => s.origin, KeyNamed::Id => s.key_id, KeyNamed::Agent => agent }, &secret(7)))?;
        let held_keys = set(s.wall, vec![held_from(&key, KeyEnd::Open)?])?;
        good("a proof", good("signing", claim.sign(&key))?.verify(&held_keys, at(30)?, base::fact::Facts::None))
    };
    let other_agent = id::issue();
    for (name, other, agent) in [
        ("payload", built(s.wall, s.id, s.origin, s.agent, s.action, payload("pay 6")?, None)?, s.agent),
        ("agent", built(s.wall, s.id, s.origin, other_agent, s.action, payload("pay 5")?, None)?, other_agent),
        ("action", built(s.wall, s.id, s.origin, s.agent, id::issue(), payload("pay 5")?, None)?, s.agent),
    ] {
        if held.asks_as(&proof(other, agent)?) {
            return Err(format!("a trigger asks as a claim of another {name}"));
        }
    }
    Ok(())
}

#[test]
fn enforced_a_signing_key_belongs_to_the_claims_origin() -> Result<(), String> {
    let s = Setup::new();
    let foreign = good("a key", OriginKey::new(|named| match named { KeyNamed::Origin => id::issue(), KeyNamed::Id => s.key_id, KeyNamed::Agent => s.agent }, &secret(7)))?;
    want("signing as another origin", s.claim(None)?.sign(&foreign), Refusal::KeyOfAnotherOrigin)
}

#[test]
fn correct_a_custom_key_of_0_or_256_bytes_or_white_space_is_refused() -> Result<(), String> {
    let s = Setup::new();
    let pay = payload("pay 5")?;
    want("0 bytes", s.claim_result(pay, Some("")), Refusal::CustomKeyLength)?;
    want("256 bytes", s.claim_result(pay, Some(&"k".repeat(256))), Refusal::CustomKeyLength)?;
    want("128 two-byte characters, 256 bytes", s.claim_result(pay, Some(&"\u{00E9}".repeat(128))), Refusal::CustomKeyLength)?;
    want("spaces", s.claim_result(pay, Some("   ")), Refusal::CustomKeyBlank)?;
    want("a tab and a line break", s.claim_result(pay, Some("\t\n")), Refusal::CustomKeyBlank)?;
    want("an ideographic space", s.claim_result(pay, Some("\u{3000}")), Refusal::CustomKeyBlank)?;
    want("a no-break space and a thin space", s.claim_result(pay, Some("\u{00A0}\u{2009}")), Refusal::CustomKeyBlank)?;
    let one = s.claim(Some("k"))?;
    let longest = s.claim(Some(&"k".repeat(255)))?;
    let padded = s.claim(Some(" a b "))?;
    if *one.custom() == trigger::claim::Custom::Key(String::from("k")) && matches!(longest.custom(), trigger::claim::Custom::Key(key) if key.len() == 255) && *padded.custom() == trigger::claim::Custom::Key(String::from(" a b ")) {
        Ok(())
    } else {
        Err(String::from("a good custom key was changed by its parser"))
    }
}

#[test]
fn correct_a_secret_under_32_bytes_and_a_proof_not_32_bytes_are_refused() -> Result<(), String> {
    want("31 bytes", OriginKey::new(|named| match named { KeyNamed::Origin => id::issue(), KeyNamed::Id => id::issue(), KeyNamed::Agent => id::issue() }, &[1_u8; 31]), Refusal::SecretNotThirtyTwoBytes)?;
    let s = Setup::new();
    want("a proof of 63 bytes", s.claim(None)?.received(id::issue(), &[0_u8; 63]), Refusal::ProofNotSixtyFourBytes)?;
    want("a proof of 65 bytes", s.claim(None)?.received(id::issue(), &[0_u8; 65]), Refusal::ProofNotSixtyFourBytes)?;
    good("a proof of 64 bytes", s.claim(None)?.received(id::issue(), &[0_u8; 64])).map(|_ok| ())
}

#[test]
fn correct_a_public_key_from_outside_is_32_bytes_of_a_point_of_the_curve() -> Result<(), String> {
    let (origin, key_id, agent) = (id::issue(), id::issue(), id::issue());
    let named = |name: KeyNamed| match name {
        KeyNamed::Origin => origin,
        KeyNamed::Id => key_id,
        KeyNamed::Agent => agent,
    };
    let public = good("the origin's key", OriginKey::new(named, &secret(7)))?.public();
    let read = good("its own bytes read back", key::PublicKey::parse(named, &public.bytes()))?;
    if read != public {
        return Err(String::from("a public key read back from its own bytes is another key"));
    }
    want("31 bytes", key::PublicKey::parse(named, &[1_u8; 31]), Refusal::PublicKeyInvalid)?;
    want("33 bytes", key::PublicKey::parse(named, &[1_u8; 33]), Refusal::PublicKeyInvalid)?;
    // y = 2 (little endian) has no x on the curve: x squared is not a square modulo 2^255 - 19.
    let mut off_curve = vec![2_u8];
    off_curve.extend([0_u8; 31]);
    want("32 bytes that are no point of the curve", key::PublicKey::parse(named, &off_curve), Refusal::PublicKeyInvalid)?;
    if Refusal::PublicKeyInvalid.code() == "JG403" { Ok(()) } else { Err(String::from("the code of PublicKeyInvalid is not JG403")) }
}

#[test]
fn enforced_the_secret_is_never_printed() -> Result<(), String> {
    // Fixed ids, so the printed text is the same on every run: a random id's hex text can hold "65" or "4141" and
    // fail the check while no secret was printed. 00000000-0000-7000-8000-00000000000n holds none of the needles.
    let fixed = |last: u8| {
        id::from_bytes([0, 0, 0, 0, 0, 0, 0x70, 0, 0x80, 0, 0, 0, 0, 0, 0, last]).map_err(|r| format!("a fixed id refused: {r:?}"))
    };
    let (origin, key_id, agent) = (fixed(1)?, fixed(2)?, fixed(3)?);
    let key = good("a key", OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => key_id, KeyNamed::Agent => agent }, &secret(0x41)))?;
    let shown = format!("{key:?}");
    let leaked = ["65", "4141", "AAAA", "0x41"].iter().any(|needle| shown.contains(needle));
    if shown.contains("redacted") && !leaked {
        Ok(())
    } else {
        Err(format!("a key printed as {shown}"))
    }
}

#[test]
fn deterministic_the_same_fields_give_the_same_leaf_and_any_changed_field_changes_it() -> Result<(), String> {
    let s = Setup::new();
    let leaf_at = |wall: Uuid, claim: Claim, key: OriginKey, micros: i64| -> Result<[u8; 32], String> {
        let received = good("signing", claim.sign(&key))?;
        written(good("a proof", received.verify(&set(wall, vec![held_from(&key, KeyEnd::Open)?])?, at(micros)?, base::fact::Facts::None))?, s.tx).map(|t| t.leaf())
    };
    let leaf_under = |claim: Claim, key: OriginKey| leaf_at(s.wall, claim, key, 20);
    let plain = || s.claim(None);
    let one = leaf_under(plain()?, s.key(7)?)?;
    let again = leaf_under(plain()?, s.key(7)?)?;
    if one != again {
        return Err(String::from("the same fields gave two leaves"));
    }
    let origin2 = id::issue();
    let key_of = |origin: Uuid, id: Uuid, agent: Uuid, byte: u8| good("a key", OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => id, KeyNamed::Agent => agent }, &secret(byte)));
    let claim = |wall, id, origin, agent, action, text, custom| built(wall, id, origin, agent, action, payload(text)?, custom);
    let other_wall = id::issue();
    let variants = [
        ("wall", leaf_at(other_wall, claim(other_wall, s.id, s.origin, s.agent, s.action, "pay 5", None)?, s.key(7)?, 20)?),
        ("id", leaf_under(claim(s.wall, id::issue(), s.origin, s.agent, s.action, "pay 5", None)?, s.key(7)?)?),
        ("origin", leaf_under(claim(s.wall, s.id, origin2, s.agent, s.action, "pay 5", None)?, key_of(origin2, s.key_id, s.agent, 7)?)?),
        ("agent", {
            let agent = id::issue();
            leaf_under(claim(s.wall, s.id, s.origin, agent, s.action, "pay 5", None)?, key_of(s.origin, s.key_id, agent, 7)?)?
        }),
        ("action", leaf_under(claim(s.wall, s.id, s.origin, s.agent, id::issue(), "pay 5", None)?, s.key(7)?)?),
        ("payload", leaf_under(claim(s.wall, s.id, s.origin, s.agent, s.action, "pay 6", None)?, s.key(7)?)?),
        ("custom key present", leaf_under(claim(s.wall, s.id, s.origin, s.agent, s.action, "pay 5", Some("a"))?, s.key(7)?)?),
        ("custom key text", leaf_under(claim(s.wall, s.id, s.origin, s.agent, s.action, "pay 5", Some("b"))?, s.key(7)?)?),
        ("time", leaf_at(s.wall, plain()?, s.key(7)?, 21)?),
        ("secret", leaf_under(plain()?, s.key(9)?)?),
        ("key id", leaf_under(plain()?, key_of(s.origin, id::issue(), s.agent, 7)?)?),
    ];
    for (name, other) in variants {
        if other == one {
            return Err(format!("a changed {name} gave the same leaf"));
        }
    }
    Ok(())
}

/// A stored trigger row held to its leaf with no facts: the trigger these checks prove states none.
fn read_trigger(row: &Row) -> Result<Trigger<base::mark::Read>, Refusal> {
    StoredRow::<base::mark::Read>::read(row)?.checked(Vec::new())
}

fn proven(s: &Setup, custom: Option<&str>) -> Result<Trigger, String> {
    let key = s.key(7)?;
    let received = good("signing", s.claim(custom)?.sign(&key))?;
    written(good("a proof", received.verify(&set(s.wall, vec![held_from(&key, KeyEnd::Open)?])?, at(20)?, base::fact::Facts::None))?, s.tx)
}

/// The trigger an act makes of `proven` (Decided 2026-11-13b, docs/founder-rulings.md#the-test): `Trigger::written`, which
/// `Act::begin` calls with the id of its first round's transaction, `tx`, which the trigger's leaf holds. The proven claim
/// moves into it: a proven claim has one owner. One `tx` serves every trigger of a check, so two triggers differ only by what
/// the check changes.
fn written(proven: Proven, tx: Uuid) -> Result<Trigger, String> {
    Trigger::written(proven, tx, record::start::Under::of("Trigger", 1).map_err(|r| format!("{r:?}"))?).map_err(|r| format!("a trigger refused: {r:?}"))
}


#[test]
fn audited_a_stored_trigger_reads_back_as_itself_and_a_changed_row_is_refused() -> Result<(), String> {
    let s = Setup::new();
    for custom in [None, Some("order-1")] {
        let trigger = proven(&s, custom)?;
        let row = Row::<Strict>::of(&trigger.row())?;
        let read = read_trigger(&row).map_err(|r| format!("a stored trigger refused: {r:?}"))?;
        if read != trigger {
            return Err(String::from("a stored trigger read back as another"));
        }
        let unchecked = good("a stored row", StoredRow::<base::mark::Read>::read(&row))?;
        if good("its fields' leaf", unchecked.recomputed(Vec::new()))? != unchecked.stored_leaf() {
            return Err(String::from("a row the engine wrote holds a leaf that is not its fields'"));
        }
    }
    let trigger = proven(&s, None)?;
    let mut tampered = Row::<Strict>::of(&trigger.row())?;
    tampered.set(&Column::Leaf, Cell::Leaf(payload("another")?))?;
    want("a leaf that is not the fields'", read_trigger(&tampered), Refusal::LeafMismatch)?;
    let unchecked = good("a tampered row as stored", StoredRow::<base::mark::Read>::read(&tampered))?;
    if good("its fields' leaf", unchecked.recomputed(Vec::new()))? == unchecked.stored_leaf() {
        return Err(String::from("a row with another leaf read as consistent"));
    }
    let mut retimed = Row::<Strict>::of(&trigger.row())?;
    retimed.set(&Column::Time, Cell::Time(at(21)?))?;
    want("a time that is not the one the leaf holds", read_trigger(&retimed), Refusal::LeafMismatch)?;
    let mut no_time = Row::<Strict>::of(&trigger.row())?;
    no_time.set(&Column::Time, Cell::Absent(Kind::Time))?;
    match read_trigger(&no_time) {
        Err(Refusal::Unit(UnitRefusal::StoredNull)) => {}
        other => return Err(format!("a stored trigger with no time: want StoredNull, got {other:?}")),
    }
    let mut time_as_int = Row::<Strict>::of(&trigger.row())?;
    time_as_int.set(&Column::Time, Cell::Int(-1))?;
    match read_trigger(&time_as_int) {
        Err(Refusal::Unit(UnitRefusal::StoredKindMismatch)) => {}
        other => return Err(format!("a stored time of another kind: want StoredKindMismatch, got {other:?}")),
    }
    let mut blank = Row::<Strict>::of(&trigger.row())?;
    blank.set(&Column::CustomKey, Cell::Text(String::from("  ")))?;
    want("a stored blank custom key", read_trigger(&blank), Refusal::CustomKeyBlank)?;
    let mut long = Row::<Strict>::of(&trigger.row())?;
    long.set(&Column::CustomKey, Cell::Text("k".repeat(256)))?;
    want("a stored custom key of 256 bytes", read_trigger(&long), Refusal::CustomKeyLength)?;
    let mut empty = Row::<Strict>::of(&trigger.row())?;
    empty.set(&Column::CustomKey, Cell::Text(String::new()))?;
    want("a stored empty custom key", read_trigger(&empty), Refusal::CustomKeyLength)?;
    let mut short_proof = Row::<Strict>::of(&trigger.row())?;
    short_proof.set(&Column::Proof, Cell::Bytes(vec![0_u8; 63]))?;
    want("a stored proof of 63 bytes", read_trigger(&short_proof), Refusal::ProofNotSixtyFourBytes)?;
    let mut null = Row::<Strict>::of(&trigger.row())?;
    null.set(&Column::Agent, Cell::Absent(Kind::Id))?;
    match read_trigger(&null) {
        Err(Refusal::Unit(UnitRefusal::StoredNull)) => Ok(()),
        other => Err(format!("a null agent: want StoredNull, got {other:?}")),
    }
}

#[test]
fn connected_a_trigger_is_a_row_with_a_key_a_unique_custom_key_per_origin_and_an_absent_column() -> Result<(), String> {
    let s = Setup::new();
    let trigger = proven(&s, None)?;
    let insert = trigger.row().insert().map_err(|r| format!("the insert refused: {r:?}"))?;
    let sql = insert.sql();
    if !sql.starts_with("INSERT INTO \"triggers\" (") || !insert.values().contains(&store::stored::Cell::Absent(store::stored::Kind::Text).value()) {
        return Err(format!("the insert is not a typed insert of a trigger with an absent custom key: {sql}"));
    }
    let table = <trigger::Row<'static, base::mark::Read> as store::stored::Stored>::table().to_string(PostgresQueryBuilder);
    for part in ["PRIMARY KEY", "UNIQUE", "CHECK", "\"proof\" bytea"] {
        if !table.contains(part) {
            return Err(format!("the table has no {part}: {table}"));
        }
    }
    if table.contains("\"custom_key\" text NOT NULL") {
        return Err(format!("the custom key column is not absent-able: {table}"));
    }
    let times = engine::schema::Step::TriggerTimes.statement().sql();
    if !times.contains("\"at\" bigint NOT NULL") {
        return Err(format!("the step gives a trigger no not-null time column: {times}"));
    }
    if !<trigger::Row<'static, base::mark::Read> as store::stored::Stored>::columns().contains(&Column::Time) {
        return Err(String::from("a trigger row does not write its time"));
    }
    Ok(())
}

#[test]
fn correct_every_refusal_has_its_own_code() -> Result<(), String> {
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../trigger/src/refusal.rs");
    let refusals = ban::table(&source, "Refusal", |code| base::code_number(code).map_err(|malformed| format!("{malformed:?}")).and_then(|number| Refusal::from_number(number).map_err(|refused| format!("{refused:?}"))), Refusal::code)?;
    let mut codes: Vec<&str> = refusals.iter().map(|r| r.code()).collect();
    let own = codes.len();
    if codes.iter().any(|c| !c.starts_with("JG4")) {
        return Err(String::from("a refusal of the trigger unit is outside JG400 to JG499"));
    }
    codes.sort_unstable();
    codes.dedup();
    if codes.len() != own {
        return Err(format!("{own} refusals share {} codes", codes.len()));
    }
    let passed = Refusal::Unit(UnitRefusal::IdNotVersion7);
    if passed.code() == UnitRefusal::IdNotVersion7.code() { Ok(()) } else { Err(String::from("a passed-up refusal shows another code")) }
}

// ---- the cause that names its node (ADR 0004, probe/trigger-node-key) ----

/// A trigger caused by a kind (no key signs it), under the custom key `custom`, by `by`, written under the transaction of the setup.
fn caused_by(s: &Setup, by: trigger::source::By, custom: &str) -> Result<Trigger, String> {
    let named = |name: Named| match name {
        Named::Wall => s.wall,
        Named::Id => s.id,
        Named::Agent => s.agent,
        Named::Action => s.action,
    };
    let claim = good("a started claim", Claim::started(named, payload("expire")?, trigger::claim::Custom::Key(custom.to_owned())))?;
    let cause = good("a cause", trigger::source::Caused::new("expire jobs", 1, by))?;
    let proven = good("a caused proof", Proven::caused(claim, cause, 20, base::fact::Facts::None))?;
    written(proven, s.tx)
}

/// The row of a caused trigger as this file's `Row` reads it: it states an absent id as an id, where the store states it as the
/// bytes it reads back, so the one absent key of a caused row is stated so.
fn caused_row(trigger: &Trigger) -> Result<Row, String> {
    let mut row = Row::<Strict>::of(&trigger.row())?;
    row.set(&Column::ProofKey, Cell::Absent(Kind::Id))?;
    Ok(row)
}

#[test]
fn deterministic_the_leaf_of_a_cause_on_a_node_changes_with_the_case_the_time_and_the_node() -> Result<(), String> {
    use trigger::source::By;
    let s = Setup::new();
    let node = id::issue();
    let leaf = |by: By| caused_by(&s, by, "k").map(|trigger| trigger.leaf());
    let one = leaf(By::TimeOn { due: 500, node })?;
    if one != leaf(By::TimeOn { due: 500, node })? {
        return Err(String::from("the same cause gave two leaves"));
    }
    let variants = [
        ("the node", leaf(By::TimeOn { due: 500, node: id::issue() })?),
        ("the due time", leaf(By::TimeOn { due: 501, node })?),
        ("the case: a time alone", leaf(By::Time(500))?),
        ("the case: an act", leaf(By::Act(node))?),
    ];
    for (name, other) in variants {
        if other == one {
            return Err(format!("a changed {name} gave the same leaf"));
        }
    }
    Ok(())
}

#[test]
fn audited_a_stored_cause_on_a_node_reads_back_as_itself_and_a_row_of_no_one_shape_is_refused_by_its_one_name() -> Result<(), String> {
    use trigger::source::By;
    let s = Setup::new();
    let node = id::issue();
    let trigger = caused_by(&s, By::TimeOn { due: 500, node }, "k")?;
    let row = caused_row(&trigger)?;
    let read = read_trigger(&row).map_err(|r| format!("a stored cause on a node refused: {r:?}"))?;
    let by = read.caused_by().map(trigger::source::Caused::by);
    if read != trigger || by != Some(By::TimeOn { due: 500, node }) {
        return Err(format!("a stored cause on a node read back as {by:?}"));
    }
    // a node and an act together, a node with no time, and a node on a signed trigger: none is a shape of the table
    let mut with_act = caused_row(&trigger)?;
    with_act.set(&Column::CausedAct, Cell::Id(id::issue()))?;
    want("a cause by a time on a node and an act", read_trigger(&with_act), Refusal::SourceNotOne)?;
    let mut no_time = caused_row(&trigger)?;
    no_time.set(&Column::CausedTime, Cell::Absent(Kind::Time))?;
    want("a cause by a node and no time", read_trigger(&no_time), Refusal::SourceNotOne)?;
    let mut signed = Row::<Strict>::of(&proven(&s, None)?.row())?;
    signed.set(&Column::CausedNode, Cell::Id(node))?;
    want("a signed trigger that names a node", read_trigger(&signed), Refusal::SourceNotOne)?;
    // the node dropped from the row leaves no shape of the source: a time on a node holds its node
    let mut dropped = caused_row(&trigger)?;
    dropped.set(&Column::CausedNode, Cell::Absent(Kind::Id))?;
    want("a node dropped from the row", read_trigger(&dropped), Refusal::SourceNotOne)?;
    let mut swapped = caused_row(&trigger)?;
    swapped.set(&Column::CausedNode, Cell::Id(id::issue()))?;
    want("another node in the row", read_trigger(&swapped), Refusal::LeafMismatch)
}

#[test]
fn correct_a_stored_source_case_no_case_has_is_refused() -> Result<(), String> {
    use trigger::source::By;
    let s = Setup::new();
    let trigger = caused_by(&s, By::TimeOn { due: 500, node: id::issue() }, "k")?;
    let mut bad = caused_row(&trigger)?;
    bad.set(&Column::SourceCase, Cell::Int(9))?;
    want_coded("a stored source case no case has", read_trigger(&bad), Refusal::SourceCaseUnknown, "JG424")
}

#[test]
fn correct_a_stored_cause_whose_origin_is_not_its_wall_is_refused() -> Result<(), String> {
    use trigger::source::By;
    let s = Setup::new();
    let trigger = caused_by(&s, By::TimeOn { due: 500, node: id::issue() }, "k")?;
    let mut elsewhere = caused_row(&trigger)?;
    elsewhere.set(&Column::Origin, Cell::Id(id::issue()))?;
    want_coded("a stored cause whose origin is not its wall", read_trigger(&elsewhere), Refusal::CausedOriginNotWall, "JG425")
}

#[test]
fn correct_a_stored_custom_key_case_no_case_has_is_refused() -> Result<(), String> {
    let mut bytes = Vec::new();
    bytes.number(9);
    let mut take = bytes.as_slice();
    want_coded("a custom key case no case has", Custom::take(&mut take), Refusal::CustomUnknown, "JG429")
}

#[test]
fn correct_a_cause_whose_source_is_signed_is_refused() -> Result<(), String> {
    let mut bytes = Vec::new();
    Pinned::of("expire jobs", 1).map_err(|r| format!("a pinned kind refused: {r:?}"))?.put(&mut bytes);
    bytes.number(1);
    let mut take = bytes.as_slice();
    want_coded("a cause whose source is signed", trigger::source::Caused::take(&mut take), Refusal::CauseSigned, "JG430")
}

#[test]
fn connected_the_triggers_table_holds_the_node_of_a_cause_and_its_check_names_four_shapes() -> Result<(), String> {
    let table = <trigger::Row<'static, base::mark::Read> as store::stored::Stored>::table().to_string(PostgresQueryBuilder);
    if !table.contains("\"cause_node\" bytea") || !<trigger::Row<'static, base::mark::Read> as store::stored::Stored>::columns().contains(&Column::CausedNode) {
        return Err(format!("the table or its columns hold no node of a cause: {table}"));
    }
    let check = table.split("CONSTRAINT \"triggers_source_one\"").nth(1).ok_or_else(|| format!("no source check: {table}"))?;
    let shapes = check.matches("\"cause_node\" IS NOT NULL").count();
    let absent = check.matches("\"cause_node\" IS NULL").count();
    // Five shapes since one act per changed unit (By::ActOn, 9f2cb67a): a time on a node, an act on a node, and three that hold no node.
    if shapes == 2 && absent == 3 { Ok(()) } else { Err(format!("the source check holds the node in {shapes} shapes and leaves it absent in {absent}: {check}")) }
}
