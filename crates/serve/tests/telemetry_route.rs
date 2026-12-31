//! The front's request telemetry read back through its own route (ADR 0005; docs/defects.md row 142): each request the front answers is
//! one line of the wall's log, holding its id, time, method, route, status, duration, agent, key and user-agent header; each key's use of
//! its limit counts every request it proved, within the limit or over it; a reader with no read grant is refused the read; and one wall's
//! read shows nothing of another wall's requests. The requests go through the door the listener uses (`Front::answer_read`), on a front in
//! this process over databases of its own. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use action::operation::Operation;
use base::id::{self, Uuid};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use contract::founding::Founder;
use contract::place::{KeyIds, Place};
use contract::refusal::Refusal;
use contract::state::{STATE, State, declared};
use contract::wire::{Asked, ProofBody};
use engine::command::{Command, NewGrant, Starting};
use engine::walls::Anchor;
use hyper::Request;
use node::link::Named;
use serde_json::{Value, json};
use serve::telemetry::REQUEST_HEADER;
use serve::{Front, RequestLimit, RequestLimits, Settings};
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use support::database::Database;
use support::failure::Failure;
use support::project::{Portal, run, sealer};
use trigger::claim::{Claim, Custom};
use trigger::key::{KeyNamed, OriginKey, PublicKey};

/// The code of a read refused for want of a read grant that reaches the whole wall.
const NOT_GRANTED: &str = "JG1032";

/// The user-agent headers the requests send.
const CLIENT: &str = "telemetry-test/1.0 (row 142)";
const OURS: &str = "our-client/1.0";
const THEIRS: &str = "their-client/1.0";

/// The route the grants reads are counted under, as the contract lists it.
const GRANTS_ROUTE: &str = "GET /v1/walls/{wall}/grants";

/// The route the telemetry reads are counted under, as the contract lists it.
const TELEMETRY_ROUTE: &str = "GET /v1/walls/{wall}/telemetry";

/// The requests a second the front of these tests lets a sandbox key make.
const SANDBOX_REQUESTS: u32 = 25;

/// The grants reads sent one after another before the limit is pressed.
const IN_TURN: usize = 5;

/// The bursts sent at most before one is refused over the limit.
const BURSTS: usize = 20;

/// The telemetry reads sent at most while the second the limit was made in lasts.
const RETRIES: usize = 100_000;

/// 32 bytes no other call gives.
fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// The time now, in microseconds, as the telemetry shows a time.
fn micros_now() -> Result<i64, Failure> {
    Ok(i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)?.as_micros())?)
}

/// One reply: its status, its JSON and the request id its header carries.
#[derive(Debug)]
struct Reply {
    status: u16,
    body: Value,
    request: Option<String>,
}

impl Reply {
    /// The reply must have this status and this code.
    fn refused(&self, status: u16, code: &str, what: &str) -> Result<(), Failure> {
        if self.status == status && self.body.get("code").and_then(Value::as_str) == Some(code) { Ok(()) } else { Err(Failure::unequal("the refusal", &(status, code), self).within(what)) }
    }

    /// The reply must be a 200.
    fn ok(self, what: &str) -> Result<Self, Failure> {
        if self.status == 200 { Ok(self) } else { Err(Failure::unequal("the status", &200, &self).within(what)) }
    }

    /// The reply must be refused because its key had made its limit in the second.
    fn over_limit(&self) -> bool {
        self.status == Refusal::RequestsOverLimit.status().as_u16() && self.body.get("code").and_then(Value::as_str) == Some(Refusal::RequestsOverLimit.code())
    }

    /// The id the field `field` holds.
    fn id(&self, field: &str) -> Result<Uuid, Failure> {
        Ok(id::parse(self.body.get(field).and_then(Value::as_str).ok_or_else(|| Failure::missing("text field", self).within(field))?)?)
    }
}

/// A key and the agent it signs as on one wall.
#[derive(Debug, Clone)]
struct Actor {
    wall: Uuid,
    ids: KeyIds,
    secret: Vec<u8>,
}

impl Actor {
    /// The agent.
    fn agent(&self) -> Uuid {
        self.ids.named(&KeyNamed::Agent)
    }

    /// The key's id.
    fn key_id(&self) -> Uuid {
        self.ids.named(&KeyNamed::Id)
    }

    fn key(&self) -> Result<OriginKey, Failure> {
        Ok(OriginKey::new(|named| self.ids.named(named), &self.secret)?)
    }

    /// The signer of one act.
    fn signer(&self) -> Result<trigger::claim::Signer, Failure> {
        Ok(Place::new(self.wall, self.ids.clone(), id::issue()).signer(self.key()?, id::issue())?)
    }

    /// An act of this actor, with nothing in it yet.
    fn command(&self, reason: &str) -> Result<Command, Failure> {
        Ok(Command::new(self.signer()?, String::from(reason), Vec::new())?)
    }
}

/// A front in this process, the portal that orders it, and the databases it stands on.
struct Stage {
    front: Arc<Front>,
    portal: Portal,
    _databases: [Database; 3],
}

impl Stage {
    /// A front started over three databases of its own.
    async fn made() -> Result<Self, Failure> {
        let databases = [Database::create("sandbox")?, Database::create("live")?, Database::create("keys")?];
        let [sandbox, live, keys] = &databases;
        let portal = secret();
        let public = STANDARD.encode(OriginKey::public_of(&portal)?);
        let requests = RequestLimits::new(RequestLimit::ASecond(NonZeroU32::try_from(SANDBOX_REQUESTS)?),RequestLimit::Unlimited);
        let settings = Settings::new(String::from("127.0.0.1:0"), sandbox.url().to_owned(), live.url().to_owned(), public, keys.url().to_owned()).with_requests(requests);
        let anchor = Anchor::new(Arc::new(::sealer::store::MemoryHeads::signed_by(sealer().key())), sealer().key());
        let front = Arc::new(Front::start(&settings, anchor).await?);
        let portal = Portal::of(&sent(&front, "GET", "/v1/platform", &[], &Value::Null).await?.body, &portal)?;
        Ok(Self { front, portal, _databases: databases })
    }

    /// A sandbox wall made on the portal's order and founded by its developer, who holds every operation: the developer.
    async fn founded(&self) -> Result<Actor, Failure> {
        let asked = json!({"environment": "sandbox"});
        let proof = self.portal.proof("POST", "/v1/walls", Some(&asked))?.to_string();
        let wall = sent(&self.front, "POST", "/v1/walls", &[("jowgik-proof", proof)], &asked).await?.ok("a wall made")?.id("wall")?;
        let founder = Founder::of(wall)?;
        let developer = Actor { wall, ids: KeyIds::new(id::issue(), id::issue(), founder.agent()), secret: secret() };
        let founding = founder.command(developer.signer()?, "founds the wall", &[declared(STATE)?])?;
        let body = json!({
            "command": STANDARD.encode(founding.encode()?),
            "key": {
                "origin": developer.ids.named(&KeyNamed::Origin).to_string(),
                "id": developer.key_id().to_string(),
                "agent": developer.agent().to_string(),
                "public": STANDARD.encode(OriginKey::public_of(&developer.secret)?),
            },
        });
        let path = format!("/v1/walls/{wall}/founding");
        let proof = self.portal.proof("POST", &path, Some(&body))?.to_string();
        let _founded = sent(&self.front, "POST", &path, &[("jowgik-proof", proof)], &body).await?.ok("the wall founded")?;
        Ok(developer)
    }

    /// `command` posted to its wall's acts.
    async fn act(&self, by: &Actor, command: &Command) -> Result<Reply, Failure> {
        let body = json!({"command": STANDARD.encode(command.encode()?)});
        sent(&self.front, "POST", &format!("/v1/walls/{}/acts", by.wall), &[], &body).await
    }

    /// An agent of `developer`'s wall that holds Start alone, so no read grant, with a key of its own the developer began.
    async fn narrow(&self, developer: &Actor) -> Result<Actor, Failure> {
        let agent = id::issue();
        let kind = Founder::agent_kind(developer.wall)?;
        let started = Starting::of_version_as(&kind, agent)?.stating(State::Active.stated()?);
        let _started = self.act(developer, &developer.command("starts an agent")?.starting(started)).await?.ok("the agent started")?;
        let grant = NewGrant::new(Operation::Start, &Named::Unit(agent));
        let _granted = self.act(developer, &developer.command("grants the agent Start alone")?.creating_grant(&grant)?).await?.ok("Start granted")?;
        let narrow = Actor { wall: developer.wall, ids: KeyIds::new(id::issue(), id::issue(), agent), secret: secret() };
        let public = PublicKey::parse(|named| narrow.ids.named(named), &OriginKey::public_of(&narrow.secret)?)?;
        let _begun = self.act(developer, &developer.command("begins the agent's key")?.beginning_key(public)).await?.ok("the key begun")?;
        Ok(narrow)
    }

    /// A signed request of `by` under its wall, its user-agent header `client` when one is named: the one proof of a wall operation, over
    /// the method, the path and the body.
    async fn asked(&self, by: &Actor, asked: Asked, method: &str, rest: &str, client: Option<&str>) -> Result<Reply, Failure> {
        let path = format!("/v1/walls/{}/{rest}", by.wall);
        let hash = asked.request(by.wall, method, &path, &[])?;
        let (key, place, claim) = (by.key()?, Place::new(by.wall, by.ids.clone(), id::issue()), id::issue());
        let received = Claim::new(&key, |named| place.named(claim, &named), hash, Custom::Absent)?.sign(&key)?;
        let mut headers = vec![("jowgik-proof", ProofBody::shown(&received).to_string())];
        if let Some(named) = client {
            headers.push(("user-agent", String::from(named)));
        }
        sent(&self.front, method, &path, &headers, &Value::Null).await
    }

    /// The wall's grants, read by `by`.
    async fn grants(&self, by: &Actor, client: Option<&str>) -> Result<Reply, Failure> {
        self.asked(by, Asked::Grants, "GET", "grants", client).await
    }

    /// The wall's telemetry, read by `by`, sending no user-agent header.
    async fn telemetry(&self, by: &Actor) -> Result<Reply, Failure> {
        self.asked(by, Asked::Telemetry, "GET", "telemetry", None).await
    }
}

/// One request answered by the front, through the door its listener uses.
async fn sent(front: &Front, method: &str, path: &str, headers: &[(&str, String)], body: &Value) -> Result<Reply, Failure> {
    let mut request = Request::builder().method(method).uri(path);
    for (name, value) in headers {
        request = request.header(*name, value);
    }
    let text = match body {
        Value::Null => String::new(),
        Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) | Value::Object(_) => body.to_string(),
    };
    let answer = front.answer_read(request.body(Ok(text.into_bytes())).map_err(|why| Failure::standing("a request that could not be made", &[why]))?).await;
    let status = answer.status().as_u16();
    let request = match answer.headers().get(REQUEST_HEADER) {
        Some(value) => Some(String::from(value.to_str().map_err(|why| Failure::standing("a request id that is not text", &[why]).within(value))?)),
        None => None,
    };
    Ok(Reply { status, body: serde_json::from_str(answer.body()).map_err(|why| Failure::from(why).within(answer.body()))?, request })
}

/// The one wall a telemetry read shows, which must be `wall`.
fn own(read: &Reply, wall: Uuid) -> Result<&Value, Failure> {
    match read.body.get("walls").and_then(Value::as_array).map(Vec::as_slice).ok_or_else(|| Failure::missing("walls", read))? {
        [shown_wall] if shown_wall.get("wall").and_then(Value::as_str) == Some(wall.to_string().as_str()) => Ok(shown_wall),
        other => Err(Failure::unequal("the walls a read of one wall shows, that wall alone", &wall, other)),
    }
}

/// The list `field` of a wall's telemetry.
fn listed<'a>(shown_wall: &'a Value, field: &str) -> Result<&'a [Value], Failure> {
    shown_wall.get(field).and_then(Value::as_array).map(Vec::as_slice).ok_or_else(|| Failure::missing("list", shown_wall).within(field))
}

/// The whole number `field` of `value`.
fn number(value: &Value, field: &str) -> Result<i64, Failure> {
    value.get(field).and_then(Value::as_i64).ok_or_else(|| Failure::missing("number", value).within(field))
}

/// The count `count` as the wire shows one.
fn wire(count: usize) -> Result<i64, Failure> {
    Ok(i64::try_from(count)?)
}

/// The log line of the request whose id is `id`.
fn line<'a>(shown_wall: &'a Value, id: &str) -> Result<&'a Value, Failure> {
    listed(shown_wall, "requests")?.iter().find(|each| each.get("id").and_then(Value::as_str) == Some(id)).ok_or_else(|| Failure::missing("line of the request", shown_wall).within(id))
}

/// The line must hold each field of `want` as it is there.
fn holds(line: &Value, want: &Value, what: &str) -> Result<(), Failure> {
    let fields = want.as_object().ok_or_else(|| Failure::missing("fields in what is wanted", want).within(what))?;
    for (field, value) in fields {
        if line.get(field) != Some(value) {
            return Err(Failure::unequal("the line's field", &(field, value), line).within(what));
        }
    }
    Ok(())
}

/// What a wall's telemetry counts of `by`'s key: its proofs that held, those within the limit, those over it, its peak and its limit.
/// A key the read does not list proved nothing yet.
fn key_counts(shown_wall: &Value, by: &Actor) -> Result<[i64; 5], Failure> {
    let (key, agent) = (by.key_id().to_string(), by.agent().to_string());
    let found = listed(shown_wall, "keys")?.iter().find(|each| each.get("key").and_then(Value::as_str) == Some(key.as_str()));
    match found {
        Some(each) if each.get("agent").and_then(Value::as_str) == Some(agent.as_str()) => {
            Ok([number(each, "proven")?, number(each, "within")?, number(each, "overLimit")?, number(each, "peak")?, number(each, "limit")?])
        }
        Some(each) => Err(Failure::unequal("the agent the key is under", &agent, each).within(&key)),
        None => Ok([0; 5]),
    }
}

/// The requests of every route of a wall's telemetry refused over the limit.
fn routes_over(shown_wall: &Value) -> Result<i64, Failure> {
    let mut over: i64 = 0;
    for route in listed(shown_wall, "routes")? {
        over = over.checked_add(number(route, "overLimit")?).ok_or_else(|| Failure::overflow("the sum of the routes' overLimit"))?;
    }
    Ok(over)
}

/// `count` more than `base`.
fn plus(base: i64, count: usize) -> Result<i64, Failure> {
    base.checked_add(wire(count)?).ok_or_else(|| Failure::overflow("the sum of a count and more").within(&(base, count)))
}

/// A request is one log line: the id its reply carried, its method, its route as the contract lists it, its status, the agent and key
/// its proof proved, its user-agent header, and its time and duration within the time the test saw it sent and answered. A request that
/// sent no user-agent header is a line that says so.
#[test]
fn correct_a_request_is_one_log_line_of_its_wall() -> Result<(), Failure> {
    run(async {
        let stage = Stage::made().await?;
        let developer = stage.founded().await?;
        let before = micros_now()?;
        let grants = stage.grants(&developer, Some(CLIENT)).await?.ok("the wall's grants")?;
        let after = micros_now()?;
        let id = grants.request.clone().ok_or_else(|| Failure::missing("request id the grants' reply carries", &grants))?;
        let first = stage.telemetry(&developer).await?.ok("the wall's telemetry")?;
        let shown_wall = own(&first, developer.wall)?;
        let grants_line = line(shown_wall, &id)?;
        let want = json!({
            "method": "GET",
            "route": GRANTS_ROUTE,
            "status": 200_i64,
            "agent": developer.agent().to_string(),
            "key": developer.key_id().to_string(),
            "sent": "named",
            "client": CLIENT,
        });
        holds(grants_line, &want, "the grants read's line")?;
        let (at, took) = (number(grants_line, "at")?, number(grants_line, "took")?);
        let span = after.checked_sub(before).ok_or_else(|| Failure::overflow("the time between the two reads of the clock"))?;
        if !(before..=after).contains(&at) || !(0..=span).contains(&took) {
            return Err(Failure::unequal("the time and the duration of the grants read's line, each within its range", &(before..=after, 0..=span), grants_line));
        }

        let read_id = first.request.clone().ok_or_else(|| Failure::missing("request id the telemetry's reply carries", &first))?;
        let second = stage.telemetry(&developer).await?.ok("the wall's telemetry again")?;
        let read_line = line(own(&second, developer.wall)?, &read_id)?;
        holds(read_line, &json!({"method": "GET", "route": TELEMETRY_ROUTE, "status": 200_i64, "sent": "none", "client": null}), "the telemetry read's line")
    })
}

/// A key's use of its limit counts each request it proved: five reads in turn are five more within the limit, under the sandbox's limit;
/// then reads sent together until one is refused over the limit are each counted, within or over, the peak is the limit, and each refusal
/// over the limit is counted on its route too.
#[test]
fn correct_a_keys_use_of_its_limit_counts_each_request() -> Result<(), Failure> {
    run(async {
        let stage = Arc::new(Stage::made().await?);
        let developer = stage.founded().await?;
        let limit = i64::from(SANDBOX_REQUESTS);
        let first = stage.telemetry(&developer).await?.ok("the first read")?;
        let [proven, within, over, _peak, _limit] = key_counts(own(&first, developer.wall)?, &developer)?;
        let routes_before = routes_over(own(&first, developer.wall)?)?;

        for _each in 0..IN_TURN {
            let _read = stage.grants(&developer, None).await?.ok("a read in turn")?;
        }
        let second = stage.telemetry(&developer).await?.ok("the second read")?;
        let counted = key_counts(own(&second, developer.wall)?, &developer)?;
        let in_turn = IN_TURN.checked_add(1).ok_or_else(|| Failure::overflow("the count of reads"))?;
        let (after_turn, within_turn) = (plus(proven, in_turn)?, plus(within, in_turn)?);
        let want = [after_turn, within_turn, over];
        match counted {
            [made, made_within, made_over, peak, made_limit] if [made, made_within, made_over] == want && made_limit == limit && (1..=limit).contains(&peak) => {}
            other => return Err(Failure::unequal("proven, within and over after the reads in turn, a peak within the limit, and the limit", &(want, limit), &other)),
        }

        let burst = usize::try_from(limit)?.checked_add(1).ok_or_else(|| Failure::overflow("the count of a burst"))?;
        let (mut sent_all, mut let_in, mut refused) = (0_usize, 0_usize, 0_usize);
        for _each in 0..BURSTS {
            let mut together = Vec::new();
            for _one in 0..burst {
                let (stage, developer) = (Arc::clone(&stage), developer.clone());
                together.push(tokio::spawn(async move { stage.grants(&developer, None).await }));
            }
            for each in together {
                let reply = each.await??;
                sent_all = sent_all.checked_add(1).ok_or_else(|| Failure::overflow("the count of reads"))?;
                if reply.over_limit() {
                    refused = refused.checked_add(1).ok_or_else(|| Failure::overflow("the count of refusals"))?;
                } else {
                    let _read = reply.ok("a read sent together")?;
                    let_in = let_in.checked_add(1).ok_or_else(|| Failure::overflow("the count of answers"))?;
                }
            }
            if refused > 0 {
                break;
            }
        }
        if refused == 0 {
            return Err(Failure::missing("read refused over the limit, in the bursts of this many reads", &(BURSTS, burst, limit)));
        }

        let mut retried = 0_usize;
        let last = loop {
            let reply = stage.telemetry(&developer).await?;
            if !reply.over_limit() {
                break reply.ok("the last read")?;
            }
            retried = retried.checked_add(1).ok_or_else(|| Failure::overflow("the count of retries"))?;
            if retried > RETRIES {
                return Err(Failure::unequal("the retries of the last read, at most", &RETRIES, &retried));
            }
        };
        let shown_wall = own(&last, developer.wall)?;
        let counted = key_counts(shown_wall, &developer)?;
        let over_all = refused.checked_add(retried).ok_or_else(|| Failure::overflow("the count of refusals"))?;
        let proven_all = sent_all.checked_add(1).and_then(|sent| sent.checked_add(retried)).ok_or_else(|| Failure::overflow("the count of reads"))?;
        let want = [plus(after_turn, proven_all)?, plus(within_turn, let_in.checked_add(1).ok_or_else(|| Failure::overflow("the count of answers"))?)?, plus(over, over_all)?, limit, limit];
        if counted != want {
            return Err(Failure::unequal("proven, within, over, peak and limit", &want, &counted).within(&(sent_all, refused, retried)));
        }
        let (routes_after, routes_want) = (routes_over(shown_wall)?, plus(routes_before, over_all)?);
        if routes_after != routes_want {
            return Err(Failure::unequal("the sum of the routes' overLimit", &routes_want, &routes_after));
        }
        Ok(())
    })
}

/// An agent whose only grant is Start is refused the wall's telemetry, its read refused as every whole-wall read is
/// (`Front::proven_whole`); the developer, who reads the wall, is answered by the same route, and the refused read is a line of the log
/// under the agent that asked it.
#[test]
fn enforced_an_agent_with_no_read_grant_is_refused_the_telemetry() -> Result<(), Failure> {
    run(async {
        let stage = Stage::made().await?;
        let developer = stage.founded().await?;
        let narrow = stage.narrow(&developer).await?;
        let refused = stage.telemetry(&narrow).await?;
        refused.refused(403, NOT_GRANTED, "an agent with no read grant reads the telemetry")?;
        let id = refused.request.clone().ok_or_else(|| Failure::missing("request id the refusal carries", &refused))?;
        let read = stage.telemetry(&developer).await?.ok("the developer reads the telemetry")?;
        let want = json!({"route": TELEMETRY_ROUTE, "status": 403_i64, "agent": narrow.agent().to_string(), "key": narrow.key_id().to_string()});
        holds(line(own(&read, developer.wall)?, &id)?, &want, "the refused read's line")
    })
}

/// Two walls on one front, each read by its own developer: each read shows its own wall alone, its own request, and no wall id, agent,
/// key or client of the other.
#[test]
fn isolated_one_walls_requests_never_show_in_another_walls_read() -> Result<(), Failure> {
    run(async {
        let stage = Stage::made().await?;
        let (ours, theirs) = (stage.founded().await?, stage.founded().await?);
        let ours_id = stage.grants(&ours, Some(OURS)).await?.ok("our grants")?.request.ok_or_else(|| Failure::missing("request id our reply carries", REQUEST_HEADER))?;
        let theirs_id = stage.grants(&theirs, Some(THEIRS)).await?.ok("their grants")?.request.ok_or_else(|| Failure::missing("request id their reply carries", REQUEST_HEADER))?;
        for (reader, own_id, own_client, other, other_id, other_client) in [(&ours, &ours_id, OURS, &theirs, &theirs_id, THEIRS), (&theirs, &theirs_id, THEIRS, &ours, &ours_id, OURS)] {
            let read = stage.telemetry(reader).await?.ok("a wall's telemetry")?;
            let shown_wall = own(&read, reader.wall)?;
            holds(line(shown_wall, own_id)?, &json!({"client": own_client, "agent": reader.agent().to_string()}), "the wall's own request")?;
            let text = shown_wall.to_string();
            for foreign in [other.wall.to_string(), other.agent().to_string(), other.key_id().to_string(), String::from(other_client), other_id.clone()] {
                if text.contains(&foreign) {
                    return Err(Failure::standing("a word of the other wall in the read of this one", &[foreign]).within(&text).within(&(reader.wall, other.wall)));
                }
            }
        }
        Ok(())
    })
}
