//! What the tests of an app user's sign-in stand on, made once: a front in this process over databases of its own, a trusted issuer whose
//! documents the test holds (so no test reads the network), a sandbox wall founded by its developer's key with an agent kind of the
//! developer's for its users, and the requests each party signs.

use action::operation::Operation;
use base::fact::FactValue;
use base::id::{self, Uuid};
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use contract::founding::Founder;
use contract::place::{KeyIds, Place};
use contract::refusal::Refusal;
use contract::state::{STATE, State, declared};
use contract::webhook::Address;
use contract::whole::operation_word;
use contract::wire::{Asked, ProofBody};
use ed25519_dalek::{Signer, SigningKey};
use engine::command::{Changing, Command, Declare, DeclaringCommand, FactAsk, NewGrant, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use engine::walls::Anchor;
use hyper::Request;
use node::link::Named;
use record::fact::Stance;
use serde_json::{Value, json};
use serve::token::{Documents, nonce_of};
use serve::{Front, Settings};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use support::database::Database;
use support::project::{Portal, sealer};
use trigger::claim::{Claim, Custom};
use trigger::key::{KeyNamed, OriginKey, PublicKey};
use unit::access::Access;
use unit::agent::Agent;
use unit::records::{Sensitivity, Stateful};
use unit::shelf::{Shelf, Version};

/// The issuer, its two documents' addresses, its client and its key's id.
const ISSUER: &str = "https://issuer.example";
const DISCOVERY: &str = "https://issuer.example/.well-known/openid-configuration";
const KEY_SET: &str = "https://issuer.example/keys";
const AUDIENCE: &str = "app-client";
const KID: &str = "k1";
/// The page the token key allows.
pub(crate) const PAGE: &str = "https://app.example";
/// The name of the developer's agent kind for its users.
const USER: &str = "Customer";

pub(crate) fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

/// 32 bytes no other call gives.
fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// The issuer: its signing key, and how many of its documents were read.
#[derive(Debug)]
pub(crate) struct Issuer {
    key: SigningKey,
    reads: AtomicUsize,
}

impl Issuer {
    /// How many documents were read from it.
    pub(crate) fn reads(&self) -> usize {
        self.reads.load(Ordering::SeqCst)
    }

    /// An ID token for `subject`, asked for the device key `device`.
    pub(crate) fn token(&self, subject: &str, device: &[u8; 32]) -> Result<String, String> {
        let now = id::micros(id::issue()).map_err(shown)?.div_euclid(1_000_000);
        let claims = json!({"iss": ISSUER, "sub": subject, "aud": AUDIENCE, "exp": now.saturating_add(600), "nonce": nonce_of(device)});
        let (head, body) = (URL_SAFE_NO_PAD.encode(json!({"alg": "EdDSA", "kid": KID}).to_string()), URL_SAFE_NO_PAD.encode(claims.to_string()));
        let signature = self.key.sign(format!("{head}.{body}").as_bytes());
        Ok(format!("{head}.{body}.{}", URL_SAFE_NO_PAD.encode(signature.to_bytes())))
    }
}

impl Documents for Issuer {
    fn read<'a>(&'a self, address: &'a Address) -> Pin<Box<dyn Future<Output = Result<Vec<u8>, Refusal>> + Send + 'a>> {
        let _before = self.reads.fetch_add(1, Ordering::SeqCst);
        let document = match address.as_str() {
            DISCOVERY => Ok(json!({"issuer": ISSUER, "jwks_uri": KEY_SET})),
            KEY_SET => Ok(json!({"keys": [{"kty": "OKP", "crv": "Ed25519", "kid": KID, "x": URL_SAFE_NO_PAD.encode(self.key.verifying_key().to_bytes())}]})),
            _another => Err(Refusal::IssuerKeysUnread),
        };
        Box::pin(async move { document.map(|read| read.to_string().into_bytes()) })
    }
}

/// One reply: its status and its JSON.
#[derive(Debug)]
pub(crate) struct Reply {
    pub(crate) status: u16,
    pub(crate) body: Value,
}

impl Reply {
    /// The reply must have this status and this code.
    pub(crate) fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), String> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) { Ok(()) } else { Err(format!("{what}: want {status} {code}, got {self:?}")) }
    }

    /// The reply must be a 200.
    pub(crate) fn ok(self, what: &str) -> Result<Self, String> {
        if self.status == 200 { Ok(self) } else { Err(format!("{what}: want 200, got {self:?}")) }
    }

    /// The text field `field`.
    pub(crate) fn text(&self, field: &str) -> Result<&str, String> {
        self.body.get(field).and_then(Value::as_str).ok_or_else(|| format!("no text {field} in {self:?}"))
    }

    /// The id the field `field` holds.
    pub(crate) fn id(&self, field: &str) -> Result<Uuid, String> {
        id::parse(self.text(field)?).map_err(shown)
    }
}

/// A key and the agent it signs as on one wall.
#[derive(Debug, Clone)]
pub(crate) struct Actor {
    wall: Uuid,
    ids: KeyIds,
    secret: Vec<u8>,
}

impl Actor {
    /// The agent.
    pub(crate) fn agent(&self) -> Uuid {
        self.ids.named(KeyNamed::Agent)
    }

    fn key(&self) -> Result<OriginKey, String> {
        OriginKey::new(|named| self.ids.named(named), &self.secret).map_err(shown)
    }

    /// The signer of one act.
    fn signer(&self) -> Result<trigger::claim::Signer, String> {
        Place::new(self.wall, self.ids.clone(), id::issue()).signer(self.key()?, id::issue()).map_err(shown)
    }

    /// An act of this actor, with nothing in it yet.
    pub(crate) fn command(&self, reason: &str) -> Result<Command, String> {
        Command::new(self.signer()?, String::from(reason), Vec::new()).map_err(shown)
    }
}

/// The front, the databases it stands on, and a developer's wall on it.
pub(crate) struct Scene {
    pub(crate) front: Arc<Front>,
    pub(crate) issuer: Arc<Issuer>,
    pub(crate) developer: Actor,
    pub(crate) kind: Version<Agent>,
    issuer_fact: Uuid,
    subject_fact: Uuid,
    _databases: [Database; 3],
}

impl Scene {
    /// A front in this process, and a sandbox wall founded on it whose developer holds every operation and declared the kind of its users:
    /// an agent kind that states an issuer and a sensitive subject.
    pub(crate) async fn made() -> Result<Self, String> {
        let databases = [Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?];
        let [sandbox, live, keys] = &databases;
        let portal = secret();
        let public = STANDARD.encode(OriginKey::public_of(&portal).map_err(shown)?);
        let settings = Settings::new(String::from("127.0.0.1:0"), sandbox.url().to_owned(), live.url().to_owned(), public, keys.url().to_owned());
        let issuer = Arc::new(Issuer { key: SigningKey::from_bytes(&[7; 32]), reads: AtomicUsize::new(0) });
        let anchor = Anchor::new(Arc::new(::sealer::store::MemoryHeads::signed_by(sealer().key())), sealer().key());
        let documents: Arc<dyn Documents> = Arc::<Issuer>::clone(&issuer);
        let front = Arc::new(Front::start_reading(&settings, anchor, documents).await.map_err(shown)?);
        let portal = Portal::of(&sent(&front, "GET", "/v1/platform", &[], &Value::Null).await?.body, &portal)?;
        let asked = json!({"environment": "sandbox"});
        let wall = sent(&front, "POST", "/v1/walls", &[("jowgik-proof", portal.proof("POST", "/v1/walls", Some(&asked))?.to_string())], &asked).await?.id("wall")?;

        let founder = Founder::of(wall).map_err(shown)?;
        let developer = Actor { wall, ids: KeyIds::new(id::issue(), id::issue(), founder.agent()), secret: secret() };
        let state = declared(STATE).map_err(shown)?;
        let founding = founder.command(developer.signer()?, "founds the wall", std::slice::from_ref(&state)).map_err(shown)?;
        let body = json!({
            "command": STANDARD.encode(founding.encode().map_err(shown)?),
            "key": {
                "origin": developer.ids.named(KeyNamed::Origin).to_string(),
                "id": developer.ids.named(KeyNamed::Id).to_string(),
                "agent": developer.agent().to_string(),
                "public": STANDARD.encode(OriginKey::public_of(&developer.secret).map_err(shown)?),
            },
        });
        let path = format!("/v1/walls/{wall}/founding");
        let _founded = sent(&front, "POST", &path, &[("jowgik-proof", portal.proof("POST", &path, Some(&body))?.to_string())], &body).await?.ok("the wall founded")?;

        let (issuer_fact, subject_fact) = (id::issue(), id::issue());
        let facts = [state, declared(issuer_fact).map_err(shown)?, declared(subject_fact).map_err(shown)?];
        let body = Agent::new(STATE, State::Active.text(), Sensitivity::NotSensitive, Access::Open).map_err(shown)?;
        let body = body.with(issuer_fact, Sensitivity::NotSensitive).map_err(shown)?.with(subject_fact, Sensitivity::Sensitive).map_err(shown)?;
        let kind = Shelf::<Agent>::of(wall).declared(USER, body).map_err(shown)?.1;
        let scene = Self { front, issuer, developer, kind, issuer_fact, subject_fact, _databases: databases };
        scene.kind_taken(&facts).await?;
        Ok(scene)
    }

    /// The wall declares the two facts and moves to the kind of its users, as its own project.
    async fn kind_taken(&self, facts: &[FactDeclaration]) -> Result<(), String> {
        let mut declaring = DeclaringCommand::new(self.developer.signer()?, String::from("declares what a customer states")).map_err(shown)?;
        for fact in facts.iter().filter(|fact| fact.attribute() != STATE) {
            declaring = declaring.declaring(Declare::Fact(fact.clone()));
        }
        let _declared = self.act(&Command::from(declaring)).await?.ok("the facts declared")?;
        let mut moving = self.developer.command("moves to the customer kind")?;
        for fact in Carried::moved_own(self.developer.wall, &self.kind, facts).map_err(shown)?.facts().map_err(shown)? {
            moving = moving.action_stating(fact);
        }
        let _moved = self.act(&moving).await?.ok("the kind taken")?;
        Ok(())
    }

    /// The path `rest` under the wall.
    pub(crate) fn path(&self, rest: &str) -> String {
        format!("/v1/walls/{}/{rest}", self.developer.wall)
    }

    /// `command` posted to the wall's acts.
    pub(crate) async fn act(&self, command: &Command) -> Result<Reply, String> {
        sent(&self.front, "POST", &self.path("acts"), &[], &json!({"command": STANDARD.encode(command.encode().map_err(shown)?)})).await
    }

    /// A signed request of `by` under the wall: the one proof of a wall operation, over the method, the path and the body.
    pub(crate) async fn asked(&self, by: &Actor, asked: Asked, method: &str, rest: &str, body: &Value) -> Result<Reply, String> {
        let path = self.path(rest);
        let bytes = text_of(body);
        let hash = asked.request(by.wall, method, &path, bytes.as_bytes()).map_err(shown)?;
        let (key, place, claim) = (by.key()?, Place::new(by.wall, by.ids.clone(), id::issue()), id::issue());
        let received = Claim::new(&key, |named| place.named(claim, named), hash, Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)?;
        sent(&self.front, method, &path, &[("jowgik-proof", ProofBody::shown(&received).to_string())], body).await
    }

    /// The grant node of the wall that grants `operation`, which its founding made: a role, as the wall's own read names it.
    pub(crate) async fn role(&self, operation: Operation) -> Result<Uuid, String> {
        let read = self.asked(&self.developer, Asked::Grants, "GET", "grants", &Value::Null).await?.ok("the wall's grants")?;
        let listed = read.body.get("grants").and_then(Value::as_array).ok_or_else(|| format!("no grants in {read:?}"))?;
        for grant in listed {
            if grant.get("operation").and_then(Value::as_str) == Some(operation_word(&operation)) {
                return id::parse(grant.get("grant").and_then(Value::as_str).ok_or_else(|| format!("no node in {grant}"))?).map_err(shown);
            }
        }
        Err(format!("the wall grants no {operation:?}: {read:?}"))
    }

    /// The bytes of every fact `unit` holds now, by the developer's signed read.
    pub(crate) async fn facts(&self, unit: Uuid) -> Result<Vec<Vec<u8>>, String> {
        let (by, claim) = (&self.developer, id::issue());
        let (key, place) = (by.key()?, Place::new(by.wall, by.ids.clone(), id::issue()));
        let received = Claim::new(&key, |named| place.named(claim, named), Asked::Facts.hash(unit).map_err(shown)?, Custom::Absent).map_err(shown)?.sign(&key).map_err(shown)?;
        let read = sent(&self.front, "POST", &self.path("reads"), &[], &json!({"unit": unit.to_string(), "proof": ProofBody::shown(&received)})).await?.ok("the unit's facts")?;
        let mut held = Vec::new();
        for fact in read.body.get("facts").and_then(Value::as_array).ok_or_else(|| format!("no facts in {read:?}"))? {
            held.push(STANDARD.decode(fact.get("value").and_then(Value::as_str).ok_or_else(|| format!("no value in {fact}"))?).map_err(shown)?);
        }
        Ok(held)
    }

    /// The settings of a token key whose users join `roles`.
    pub(crate) fn settings(&self, roles: &[Uuid]) -> Result<Value, String> {
        let (first, more) = roles.split_first().ok_or_else(|| String::from("a token key names a role"))?;
        Ok(json!({
            "origins": [PAGE],
            "issuers": [{"issuer": ISSUER, "discovery": DISCOVERY, "audience": AUDIENCE}],
            "kind": USER,
            "issuerFact": self.issuer_fact.to_string(),
            "subjectFact": self.subject_fact.to_string(),
            "role": first.to_string(),
            "moreRoles": more.iter().map(Uuid::to_string).collect::<Vec<_>>(),
        }))
    }

    /// A token key whose users join `roles`, as the route answers it: not yet let in by the wall.
    pub(crate) async fn token_key(&self, roles: &[Uuid]) -> Result<Reply, String> {
        self.asked(&self.developer, Asked::TokenKeys, "POST", "token-keys", &self.settings(roles)?).await?.ok("a token key made")
    }

    /// The developer's own acts that let the token key `made` sign users in: its agent started, the three operations granted to it, joined
    /// to each of `held`, and its key begun last.
    pub(crate) async fn let_in(&self, made: &Reply, held: &[Uuid]) -> Result<(), String> {
        let agent = made.id("agent")?;
        let founder = Founder::agent_kind(self.developer.wall).map_err(shown)?;
        let usher = Starting::of_version_as(&founder, agent).map_err(shown)?.stating(State::Active.stated().map_err(shown)?);
        let _started = self.act(&self.developer.command("starts the token key's agent")?.starting(usher)).await?.ok("the agent started")?;
        for operation in [Operation::Start, Operation::Join, Operation::BeginKey] {
            let grant = NewGrant::new(operation, &Named::Unit(agent));
            let _granted = self.act(&self.developer.command("grants the token key's agent")?.creating_grant(&grant).map_err(shown)?).await?.ok("a grant")?;
        }
        for role in held {
            let _joined = self.act(&self.developer.command("gives the token key's agent a role")?.joining(&Named::Unit(agent), &Named::Node(*role))).await?.ok("a role given")?;
        }
        let ids = KeyIds::new(made.id("origin")?, made.id("key")?, agent);
        let public = PublicKey::parse(|named| ids.named(named), &STANDARD.decode(made.text("public")?).map_err(shown)?).map_err(shown)?;
        let _begun = self.act(&self.developer.command("begins the token key's key")?.beginning_key(public)).await?.ok("the key begun")?;
        Ok(())
    }

    /// The sign-in of `subject` through `publishable` from `page` on the device whose secret is `device`, as the route answers it.
    pub(crate) async fn signing_in(&self, publishable: Uuid, subject: &str, page: Option<&str>, device: &[u8]) -> Result<Reply, String> {
        let public = OriginKey::public_of(device).map_err(shown)?;
        let body = json!({"publishable": publishable.to_string(), "token": self.issuer.token(subject, &public)?, "public": STANDARD.encode(public)});
        let headers: Vec<(&str, String)> = page.iter().map(|page| ("origin", String::from(*page))).collect();
        sent(&self.front, "POST", &self.path("sign-in"), &headers, &body).await
    }

    /// `subject` signed in on a new device: the user's agent and key.
    pub(crate) async fn signed_in(&self, publishable: Uuid, subject: &str) -> Result<Actor, String> {
        let device = secret();
        let reply = self.signing_in(publishable, subject, Some(PAGE), &device).await?.ok("a sign-in")?;
        Ok(Actor { wall: reply.id("wall")?, ids: KeyIds::new(reply.id("origin")?, reply.id("key")?, reply.id("agent")?), secret: device })
    }

    /// A start of one more customer unit, with its state, its issuer and a subject.
    pub(crate) fn customer(&self) -> Result<Starting, String> {
        let text = |words: &str| FactValue::text(words).map_err(shown);
        Ok(Starting::of_version(&self.kind)
            .map_err(shown)?
            .stating(State::Active.stated().map_err(shown)?)
            .stating(FactAsk::new(self.issuer_fact, text("none")?, Stance::Assert))
            .stating(FactAsk::new(self.subject_fact, text("none")?, Stance::Assert)))
    }

    /// A change of `unit` that states its issuer fact anew.
    pub(crate) fn changed(&self, unit: Uuid) -> Result<Changing, String> {
        Ok(Changing::new(unit).stating(FactAsk::new(self.issuer_fact, FactValue::text("changed").map_err(shown)?, Stance::Assert)))
    }
}

/// The bytes a request's body is sent as: none for no body.
fn text_of(body: &Value) -> String {
    match body {
        Value::Null => String::new(),
        Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) | Value::Object(_) => body.to_string(),
    }
}

/// One request answered by the front, through the door its listener uses.
pub(crate) async fn sent(front: &Front, method: &str, path: &str, headers: &[(&str, String)], body: &Value) -> Result<Reply, String> {
    let mut request = Request::builder().method(method).uri(path);
    for (name, value) in headers {
        request = request.header(*name, value);
    }
    let answer = front.answer_read(request.body(Ok(text_of(body).into_bytes())).map_err(shown)?).await;
    let status = answer.status().as_u16();
    Ok(Reply { status, body: serde_json::from_str(answer.body()).map_err(shown)? })
}
