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
use support::failure::Failure;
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
    pub(crate) fn token(&self, subject: &str, device: &[u8; 32]) -> Result<String, Failure> {
        let now = id::micros(id::issue())?.div_euclid(1_000_000);
        let claims = json!({"iss": ISSUER, "sub": subject, "aud": AUDIENCE, "exp": now.checked_add(600).ok_or_else(|| Failure::overflow("the token's expiry"))?, "nonce": nonce_of(device)});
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
    pub(crate) fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), Failure> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) { Ok(()) } else { Err(Failure::unequal("the refusal", &(status, code), self).within(what)) }
    }

    /// The reply must be a 200.
    pub(crate) fn ok(self, what: &str) -> Result<Self, Failure> {
        if self.status == 200 { Ok(self) } else { Err(Failure::unequal("the status", &200, &self).within(what)) }
    }

    /// The text field `field`.
    pub(crate) fn text(&self, field: &str) -> Result<&str, Failure> {
        self.body.get(field).and_then(Value::as_str).ok_or_else(|| Failure::missing("text field", self).within(field))
    }

    /// The id the field `field` holds.
    pub(crate) fn id(&self, field: &str) -> Result<Uuid, Failure> {
        Ok(id::parse(self.text(field)?)?)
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
        self.ids.named(&KeyNamed::Agent)
    }

    fn key(&self) -> Result<OriginKey, Failure> {
        Ok(OriginKey::new(|named| self.ids.named(named), &self.secret)?)
    }

    /// The signer of one act.
    fn signer(&self) -> Result<trigger::claim::Signer, Failure> {
        Ok(Place::new(self.wall, self.ids.clone(), id::issue()).signer(self.key()?, id::issue())?)
    }

    /// An act of this actor, with nothing in it yet.
    pub(crate) fn command(&self, reason: &str) -> Result<Command, Failure> {
        Ok(Command::new(self.signer()?, String::from(reason), Vec::new())?)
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
    token_fact: Uuid,
    _databases: [Database; 3],
}

impl Scene {
    /// A front in this process, and a sandbox wall founded on it whose developer holds every operation and declared the kind of its users:
    /// an agent kind that states an issuer and a sensitive subject.
    pub(crate) async fn made() -> Result<Self, Failure> {
        let databases = [Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?];
        let [sandbox, live, keys] = &databases;
        let portal = secret();
        let public = STANDARD.encode(OriginKey::public_of(&portal)?);
        let settings = Settings::new(String::from("127.0.0.1:0"), sandbox.url().to_owned(), live.url().to_owned(), public, keys.url().to_owned());
        let issuer = Arc::new(Issuer { key: SigningKey::from_bytes(&[7; 32]), reads: AtomicUsize::new(0) });
        let anchor = Anchor::new(Arc::new(::sealer::store::MemoryHeads::signed_by(sealer().key())), sealer().key());
        let documents: Arc<dyn Documents> = Arc::<Issuer>::clone(&issuer);
        let front = Arc::new(Box::pin(Front::start_reading(&settings, anchor, documents)).await?);
        let portal = Portal::of(&sent(&front, "GET", "/v1/platform", &[], &Value::Null).await?.body, &portal)?;
        let asked = json!({"environment": "sandbox"});
        let wall = sent(&front, "POST", "/v1/walls", &[("jowgik-proof", portal.proof("POST", "/v1/walls", Some(&asked))?.to_string())], &asked).await?.id("wall")?;

        let founder = Founder::of(wall)?;
        let developer = Actor { wall, ids: KeyIds::new(id::issue(), id::issue(), founder.agent()), secret: secret() };
        let state = declared(STATE)?;
        let founding = founder.command(developer.signer()?, "founds the wall", std::slice::from_ref(&state))?;
        let body = json!({
            "command": STANDARD.encode(founding.encode()?),
            "key": {
                "origin": developer.ids.named(&KeyNamed::Origin).to_string(),
                "id": developer.ids.named(&KeyNamed::Id).to_string(),
                "agent": developer.agent().to_string(),
                "public": STANDARD.encode(OriginKey::public_of(&developer.secret)?),
            },
        });
        let path = format!("/v1/walls/{wall}/founding");
        let _founded = sent(&front, "POST", &path, &[("jowgik-proof", portal.proof("POST", &path, Some(&body))?.to_string())], &body).await?.ok("the wall founded")?;

        let (issuer_fact, subject_fact) = (id::issue(), id::issue());
        let token_fact = id::issue();
        let facts = [state, declared(issuer_fact)?, declared(subject_fact)?, declared(token_fact)?];
        let body = Agent::new(STATE, State::Active.text(), Sensitivity::NotSensitive, Access::Open)?;
        let body = body.with(issuer_fact, Sensitivity::NotSensitive)?.with(subject_fact, Sensitivity::Sensitive)?.with(token_fact, Sensitivity::Sensitive)?;
        let kind = Shelf::<Agent>::of(wall).declared(USER, body)?.1;
        let scene = Self { front, issuer, developer, kind, issuer_fact, subject_fact, token_fact, _databases: databases };
        scene.kind_taken(&facts).await?;
        Ok(scene)
    }

    /// The wall declares the two facts and moves to the kind of its users, as its own project.
    async fn kind_taken(&self, facts: &[FactDeclaration]) -> Result<(), Failure> {
        let mut declaring = DeclaringCommand::new(self.developer.signer()?, String::from("declares what a customer states"))?;
        for fact in facts.iter().filter(|fact| fact.attribute() != STATE) {
            declaring = declaring.declaring(Declare::Fact(fact.clone()));
        }
        let _declared = self.act(&Command::from(declaring)).await?.ok("the facts declared")?;
        let mut moving = self.developer.command("moves to the customer kind")?;
        for fact in Carried::moved_own(self.developer.wall, &self.kind, facts)?.facts()? {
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
    pub(crate) async fn act(&self, command: &Command) -> Result<Reply, Failure> {
        sent(&self.front, "POST", &self.path("acts"), &[], &json!({"command": STANDARD.encode(command.encode()?)})).await
    }

    /// A signed request of `by` under the wall: the one proof of a wall operation, over the method, the path and the body.
    pub(crate) async fn asked(&self, by: &Actor, asked: Asked, method: &str, rest: &str, body: &Value) -> Result<Reply, Failure> {
        let path = self.path(rest);
        let bytes = text_of(body);
        let hash = asked.request(by.wall, method, &path, bytes.as_bytes())?;
        let (key, place, claim) = (by.key()?, Place::new(by.wall, by.ids.clone(), id::issue()), id::issue());
        let received = Claim::new(&key, |named| place.named(claim, &named), hash, Custom::Absent)?.sign(&key)?;
        sent(&self.front, method, &path, &[("jowgik-proof", ProofBody::shown(&received).to_string())], body).await
    }

    /// The grant node of the wall that grants `operation`, which its founding made: a role, as the wall's own read names it.
    pub(crate) async fn role(&self, operation: Operation) -> Result<Uuid, Failure> {
        let read = self.asked(&self.developer, Asked::Grants, "GET", "grants", &Value::Null).await?.ok("the wall's grants")?;
        let listed = read.body.get("grants").and_then(Value::as_array).ok_or_else(|| Failure::missing("grants", &read))?;
        for grant in listed {
            if grant.get("operation").and_then(Value::as_str) == Some(operation_word(&operation)) {
                return Ok(id::parse(grant.get("grant").and_then(Value::as_str).ok_or_else(|| Failure::missing("node of the grant", grant))?)?);
            }
        }
        Err(Failure::missing("grant of the operation", &read).within(&operation))
    }

    /// The bytes of every fact `unit` holds now, by the developer's signed read.
    pub(crate) async fn facts(&self, unit: Uuid) -> Result<Vec<Vec<u8>>, Failure> {
        let (by, claim) = (&self.developer, id::issue());
        let (key, place) = (by.key()?, Place::new(by.wall, by.ids.clone(), id::issue()));
        let received = Claim::new(&key, |named| place.named(claim, &named), Asked::Facts.hash(unit)?, Custom::Absent)?.sign(&key)?;
        let read = sent(&self.front, "POST", &self.path("reads"), &[], &json!({"unit": unit.to_string(), "proof": ProofBody::shown(&received)})).await?.ok("the unit's facts")?;
        let mut held = Vec::new();
        for fact in read.body.get("facts").and_then(Value::as_array).ok_or_else(|| Failure::missing("facts", &read))? {
            let value = fact.get("value").and_then(Value::as_str).ok_or_else(|| Failure::missing("value of the fact", fact))?;
            held.push(STANDARD.decode(value).map_err(|why| Failure::standing("a value that is not base64", &[why]).within(fact))?);
        }
        Ok(held)
    }

    /// The settings of a token key whose users join `roles`.
    pub(crate) fn settings(&self, roles: &[Uuid]) -> Result<Value, Failure> {
        let (first, more) = roles.split_first().ok_or_else(|| Failure::missing("role for the token key to name", roles))?;
        Ok(json!({
            "origins": [PAGE],
            "issuers": [{"issuer": ISSUER, "discovery": DISCOVERY, "audience": AUDIENCE}],
            "kind": USER,
            "issuerFact": self.issuer_fact.to_string(),
            "subjectFact": self.subject_fact.to_string(),
            "tokenFact": self.token_fact.to_string(),
            "role": first.to_string(),
            "moreRoles": more.iter().map(Uuid::to_string).collect::<Vec<_>>(),
        }))
    }

    /// A token key whose users join `roles`, as the route answers it: not yet let in by the wall.
    pub(crate) async fn token_key(&self, roles: &[Uuid]) -> Result<Reply, Failure> {
        self.asked(&self.developer, Asked::TokenKeys, "POST", "token-keys", &self.settings(roles)?).await?.ok("a token key made")
    }

    /// The developer's own acts that let the token key `made` sign users in: its agent started, the three operations granted to it, joined
    /// to each of `held`, and its key begun last.
    pub(crate) async fn let_in(&self, made: &Reply, held: &[Uuid]) -> Result<(), Failure> {
        let agent = made.id("agent")?;
        let founder = Founder::agent_kind(self.developer.wall)?;
        let usher = Starting::of_version_as(&founder, agent)?.stating(State::Active.stated()?);
        let _started = self.act(&self.developer.command("starts the token key's agent")?.starting(usher)).await?.ok("the agent started")?;
        let keeping = NewGrant::new(Operation::State, &Named::Unit(agent)).within(engine::grant::Clause::Kind(String::from(USER))).within(engine::grant::Clause::Fields([self.token_fact].into()));
        let _keeps = self.act(&self.developer.command("grants the token key's agent the token's fact alone")?.creating_grant(&keeping)?).await?.ok("a narrowed grant")?;
        for operation in [Operation::Start, Operation::Join, Operation::BeginKey] {
            let grant = NewGrant::new(operation, &Named::Unit(agent));
            let _granted = self.act(&self.developer.command("grants the token key's agent")?.creating_grant(&grant)?).await?.ok("a grant")?;
        }
        for role in held {
            let _joined = self.act(&self.developer.command("gives the token key's agent a role")?.joining(&Named::Unit(agent), &Named::Node(*role))).await?.ok("a role given")?;
        }
        let ids = KeyIds::new(made.id("origin")?, made.id("key")?, agent);
        let bytes = STANDARD.decode(made.text("public")?).map_err(|why| Failure::standing("a public key that is not base64", &[why]).within(made))?;
        let public = PublicKey::parse(|named| ids.named(named), &bytes)?;
        let _begun = self.act(&self.developer.command("begins the token key's key")?.beginning_key(public)).await?.ok("the key begun")?;
        Ok(())
    }

    /// The sign-in of `subject` through `publishable` from `page` on the device whose secret is `device`, as the route answers it.
    pub(crate) async fn signing_in(&self, publishable: Uuid, subject: &str, page: Option<&str>, device: &[u8]) -> Result<Reply, Failure> {
        let public = OriginKey::public_of(device)?;
        let body = json!({"publishable": publishable.to_string(), "token": self.issuer.token(subject, &public)?, "public": STANDARD.encode(public)});
        let headers: Vec<(&str, String)> = page.iter().map(|page| ("origin", String::from(*page))).collect();
        sent(&self.front, "POST", &self.path("sign-in"), &headers, &body).await
    }

    /// `subject` signed in on a new device: the user's agent and key.
    pub(crate) async fn signed_in(&self, publishable: Uuid, subject: &str) -> Result<Actor, Failure> {
        let device = secret();
        let reply = self.signing_in(publishable, subject, Some(PAGE), &device).await?.ok("a sign-in")?;
        Ok(Actor { wall: reply.id("wall")?, ids: KeyIds::new(reply.id("origin")?, reply.id("key")?, reply.id("agent")?), secret: device })
    }

    /// A start of one more customer unit, with its state, its issuer and a subject.
    pub(crate) fn customer(&self) -> Result<Starting, Failure> {
        Ok(Starting::of_version(&self.kind)?
            .stating(State::Active.stated()?)
            .stating(FactAsk::new(self.issuer_fact, FactValue::text("none")?, Stance::Assert))
            .stating(FactAsk::new(self.subject_fact, FactValue::text("none")?, Stance::Assert)))
    }

    /// A change of `unit` that states its issuer fact anew.
    pub(crate) fn changed(&self, unit: Uuid) -> Result<Changing, Failure> {
        Ok(Changing::new(unit).stating(FactAsk::new(self.issuer_fact, FactValue::text("changed")?, Stance::Assert)))
    }

    /// One request answered with its status, JSON body and headers.
    pub(crate) async fn answered(&self, method: &str, path: &str, headers: &[(&str, String)], body: &Value) -> Result<(u16, Value, Vec<(String, String)>), Failure> {
        let mut request = Request::builder().method(method).uri(path);
        for (name, value) in headers {
            request = request.header(*name, value);
        }
        let answer = self.front.answer_read(request.body(Ok(text_of(body).into_bytes())).map_err(|why| Failure::standing("a request that could not be made", &[why]))?).await;
        let status = answer.status().as_u16();
        let headers = answer.headers().iter().map(|(name, value)| (name.as_str().to_owned(), String::from_utf8_lossy(value.as_bytes()).into_owned())).collect();
        let text = answer.body().clone();
        let body = if text.is_empty() { Value::Null } else { serde_json::from_str(&text).map_err(|why| Failure::from(why).within(&text))? };
        Ok((status, body, headers))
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
pub(crate) async fn sent(front: &Front, method: &str, path: &str, headers: &[(&str, String)], body: &Value) -> Result<Reply, Failure> {
    let mut request = Request::builder().method(method).uri(path);
    for (name, value) in headers {
        request = request.header(*name, value);
    }
    let answer = front.answer_read(request.body(Ok(text_of(body).into_bytes())).map_err(|why| Failure::standing("a request that could not be made", &[why]))?).await;
    let status = answer.status().as_u16();
    Ok(Reply { status, body: serde_json::from_str(answer.body()).map_err(|why| Failure::from(why).within(answer.body()))? })
}
