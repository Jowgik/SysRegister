//! The wire contract (ADR 0005 section 5): every route body, typed answer, parser, proof, hash, refusal code and definition-file
//! shape a caller compiles against, and nothing that listens on a socket. A request is parsed here once into its typed form and a
//! reply is shaped here from the engine's rows; the HTTP server that dispatches it over hyper is `serve`, and the two processes are
//! `front`. The contract carries no engine wall, no database connection and no listener, so a client takes this crate alone to make
//! and prove its requests.

pub mod acts;
pub mod answer;
pub mod anchored;
pub mod app_refusal;
pub mod attributes;
pub mod customer;
pub mod definitions;
pub mod effect;
pub mod export;
pub mod founding;
pub mod graph;
pub mod grouped;
pub mod key_file;
pub mod key_words;
pub mod membership_def;
pub mod names;
pub mod operation;
pub mod operation_def;
pub mod place;
pub mod refusal;
pub mod sdk_codes;
pub mod sdk_scope;
pub mod sdk_words;
pub mod secret;
pub mod service;
pub mod state;
pub mod token;
pub mod trigger_def;
pub mod units;
pub mod updates;
pub mod usage;
pub mod webhook;
pub mod whole;
pub mod wire;

/// The version of the routes' contract (ADR 0005 section 5, bar 12): a change of a route's shape is a new version. Version 2: a
/// read shows each fact's stance by its number (`record::fact::Stance`), not as a yes/no "asserted". Version 3: an act may be the
/// developer's own signed JSON body (`BodyActBody`), and every body's fields are shown as a schema written from the one declaration
/// of the wire type (`wire_types!`), not as text; an applied act's reply names the units it made a version of (`units`), and a body
/// the engine reads as no body is refused 400 with the engine's own code and words (JG1700 to JG1702). Version 4: the read routes the
/// developer console waits on, each answer typed in the contract (`answer`): the members of a node. Version 5: the wall's signed heads
/// and a kind's declaring act as its wall sealed it (`anchored`), and the kinds answer shows what a kind's body holds that it did not
/// (a membership's states and rules, an operation's guards, an entity's measures and sides). Version 6: the developer layer: the deploy
/// route, a product's live and sandbox foundings optional in its creation with the live wall founded by its own route under the
/// project's sealed Agent act, and the routes that start, change and read units by kind and fact names (all additions). Version 7: the
/// front makes the developer's keys (all additions): a wall's body may leave out its founding command and first key, and the front
/// founds it with a one-time key it ends, beginning the developer's Sandbox and Production keys, whose secrets the product's creation
/// answers once; a product's creation and its live wall's founding may carry the portal's second factor; and one route, `GET
/// /v1/keys/{key}/place`, tells a key where it signs. Version 8: a fact is shown by its name and declared type (all additions to the
/// answers): the kinds answer's facts are `{attribute, name, type, limits, sensitive}`, and a unit's versions read shows each fact's
/// `name`, null for a fact declared before names were stated. Version 9: a link a kind declares (founder-rulings.md#place, 2026-12-01): a
/// start in a body may carry `links`, each a field of its kind and the unit it names, which the engine expands into the start's nodes in
/// the one act (a body signed before version 9 names none and replays as written), and a unit read by names shows its `links`, each the
/// field, the linked unit and the node that joins the two (all additions). Version 10: a product, a developer and an organization have one
/// id each, issued on the platform wall of the control plane's own engine and carried to the product's engine (all additions, a body
/// without the new fields reads as before): `POST /v1/platform/developer` may carry `carried`, the developer's id and the organization's,
/// which the engine starts them under, and sent again with the same ids finishes what a stopped start left and answers the same ids;
/// `POST /v1/platform/products` may leave out `project`, which records the product with its name and organization and founds no wall, or
/// carry `product` beside `project`, the id the product is started under, refused JG1575 before any wall is founded when the engine holds
/// it. Half a body is refused at the parser: JG1571 (`carried` without both ids, or the same id twice), JG1572 (`product` without
/// `project`), JG1573 (a live wall, a sandbox wall or a second factor without `project`); ids held by another account or name are refused
/// JG1574. The front keeps a key of its own for each project it founds (`keeper`), in place of version 7's one-time key, and three routes
/// use it for the product's keyholder: `POST /v1/platform/products/{product}/keys` makes a new secret key and shows its secret once,
/// `GET` of the same path lists the keys with no secret, and `POST /v1/platform/products/{product}/keys/{key}/end` ends one. A product's
/// creation that stopped, its live wall's founding and its sandbox wall's are each finished by the same request sent again. Version 10 also
/// takes the portal's proof on `POST /v1/walls` and `POST /v1/walls/{wall}/founding` (the `jowgik-proof` header, over the request as every
/// platform route's is): a wall is issued and founded on the portal's order alone. No release of version 10 had been answered to a customer
/// when this was written, so the number stays; a request with no such header is refused JG1513 where it was answered before. Version 11
/// takes the claim's optional custom key, the idempotency key of an act, on the proof body of a signed body act. Version 12 adds
/// `GET /v1/walls/{wall}/usage` (ADR 0008), a signed wall read of the wall's usage meters in its current UTC calendar month: its
/// period, `databaseBytes` measured at the read and every other meter unknown, each meter an object of `value`, `unit`, `status`,
/// `source` and `measuredAt`, with the answer's keys in camelCase. Version 13 adds the optional `environment` to the body of
/// `POST /v1/walls/{wall}/founding`, the environment the wall was issued in, so a front that paused or restarted between the issue and the
/// founding takes the wall up in it (defect 100); a body without it is version 12's and is founded only by the front that issued its wall.
/// Version 14 was held for the product's deletion route (ADR 0011) and carries no change of its own; the route came in version 17. Version 15 adds `erasures` to an act's body (ADR 0012 step 2): a list, each an
/// object of `unit` and `facts`, the ids of the unit and of at least one fact a kind in force marks sensitive (JG1707 for none). The act
/// is the operation Erase; it is refused whole and recorded, JG814, when a fact named is not marked sensitive, and once it is in the record
/// the keys of the values of those facts stated before it are destroyed, so a read of them answers erased. A body without the list is
/// version 14's or earlier and is stored, hashed and replayed as it was; a command in the old form (`CommandActBody`) of version 15 holds
/// the list after its other parts, and one without it hashes and decodes as before. Version 16 adds the five wall operations
/// routes protected by `Asked` 16 to 20 and `monthlyActiveUsers` on the usage answer. Version 17 adds
/// `POST /v1/platform/products/{product}/delete` (ADR 0011), on the portal's proof, its body the ordering `developer`: the owner of the
/// product's organization closes the product, every key of its walls ends (JG409 after), and its walls are kept; a developer who is not the
/// owner is refused JG1576, and a product with a wall founded by the developer's own key JG1578 before any act. A product closing or
/// closed is refused JG1577 by the key, live wall and member routes. Version 18 adds `GET /v1/walls/{wall}/exports/{through}`, on the
/// wall's proof under `Asked` 19 over the method and the target, its answer the wall's dump to plain Postgres through the act
/// `through` (way 1: each kind a table plus its history table, `serve::export`), made when it is asked and kept nowhere; and
/// `POST /v1/walls/{wall}/exports`, whose answer is unchanged, answers the export's tables and the dump's address in place of JG1595.
/// Version 19 adds the optional `suiteExit` to the body of `POST /v1/walls/{wall}/readiness-runs` (founder-rulings.md 2026-12-17
/// "4. ok"): the exit status of the product's own suite, which readiness check 6 reads, 0 passing and any other failing; a body without
/// it is version 18's, and its check 6 fails as not measured. The answer is unchanged. Version 19 also refuses, JG1579 with the fault
/// as its cause, a `POST /v1/walls/{wall}/webhooks` whose `url` is not a public https address (`webhook::Address`; founder, 2026-12-17:
/// "fix the security hole too"), and refuses a service file of the operations routes that is not written or read with one code per
/// cause, JG1900 to JG1906 (`service::Refusal`), in place of the engine's fieldless JG608; production answers version 13, so no
/// customer was answered version 19 and the number stays.
/// Version 20 reads a wall in pages and counts (founder, 2026-12-17: "think what happens when we have 1000 users and orgs. it will
/// become bloated"; "yes" to 19 to 20): `GET /v1/walls/{wall}/acts` answers one page, newest first, of at most `limit` acts (1 to 100,
/// 100 when left out) after the cursor `after`, with `next` the cursor of the page after it (`contract::acts`); and
/// `GET /v1/walls/{wall}/acts/count` answers how many acts of a window were accepted and refused, by code, listing none;
/// `GET /v1/walls/{wall}/units/count` answers how many units of each kind the read grant reaches, from the writer's memory, listing
/// none; and `GET /v1/walls/{wall}/units?kind={name}&limit={n}&after={cursor}` answers one page of the kind's units (`contract::units`),
/// while `?kind={name}` alone answers every unit as before.
/// Version 21 adds, on the portal's proof, `POST /v1/platform/organizations/{organization}/developers`, which starts an invited person
/// as a developer of the organization with no organization of their own (founder, 2026-12-17: "yes."); and, each ordered by the owner of
/// the product's organization, refused JG1576 for any other: `POST /v1/platform/products/{product}/rename`, `/stop` and `/restore`
/// (ADR 0017, points 1 and 3) and `/members/{member}/remove`. A write to a stopped product is refused JG1623. It adds
/// `GET /v1/walls/{wall}/agents/{agent}/keys`, a signed read under `Asked` 34 of an agent's keys and the grants it was given; and every
/// signed request of a wall but an act, whose own grant the writer judges, is refused JG1032 for an agent that holds no grant there.
/// Version 21 also reads an act whole and a wall's definitions back (defects.md rows 129, 133, 139 and 145; all additions):
/// `GET /v1/walls/{wall}/outcomes/{transaction}` shows the kind version the act ran under, what it called, the grant it used, its block and
/// the versions and facts it made; an act of `GET /v1/walls/{wall}/acts` its `operation` and the operation kind it `called`; a unit of a
/// units read its `startedAt`. Three signed reads, each a page: `GET /v1/walls/{wall}/units/{unit}/nodes` under `Asked` 24,
/// `GET /v1/walls/{wall}/grants` under 25 and `GET /v1/walls/{wall}/kinds/{kind}/versions` under 26; and, on the portal's proof,
/// `GET /v1/platform/operations`, the acts of every environment over a window. The usage answer holds `requests`, `clientErrors` and
/// `serverErrors`, of the month and of each day, and the telemetry answer each route's `timeouts`; a body that does not come within the
/// front's read deadline is refused JG1599, with the status 408 it was answered before.
/// Version 22 signs in a product's own users (ADR 0005:71; defects.md row 128; all additions): `POST /v1/walls/{wall}/token-keys` makes a
/// token key and `GET` on the same path lists the wall's, each signed under `Asked` 35 and refused JG1032 for a reader that does not read
/// the whole wall; and `POST /v1/walls/{wall}/sign-in`, which carries no proof but the ID token in its body and the browser's `Origin`
/// header, answers where the device's key signs (JG1800 to JG1819).
/// Version 23 reads a unit's statement, its state at a system time and its state at a business date (customer-reads; all additions):
/// `GET /v1/walls/{wall}/units/{unit}/statement` under `Asked` 27, `GET /v1/walls/{wall}/units/{unit}/as-of` under 28 and
/// `GET /v1/walls/{wall}/units/{unit}/dated` under 29.
/// Version 24 adds `operations` and `grants` to an act's outcome and `operations` to a row of the acts list, each an addition
/// that leaves the earlier fields in place.
/// Version 25 adds a refusal answer's `class` field (row 135), each refusal code in one class of one exhaustive table.
/// Version 26 adds the platform's administration's orders on a product (ADR 0017, points 1 and 3; all additions):
/// `POST /v1/platform/products/{product}/admin/stop` and `/admin/restore`, proven by the portal's proof, their body the order's `reason`;
/// and the kinds answer's node field `inner`, the inner kind a nested kind names (row 14); and the telemetry answers' `at` and `since`
/// read from the request log the database keeps (row 142).
/// Version 27 adds `POST /v1/walls/{wall}/graph`, one signed graph read over a wall's units, nodes, members, versions and facts
/// under `Asked` 36 (ADR 0019; all additions).
/// Version 28 names a wall under its product (gap 1): every path of a wall but its founding is
/// `/v1/products/{product}/walls/{wall}/...`, and carries the same product in the header `x-sreg-product`; a request without the header is
/// refused JG1637, one whose header names another product JG1638, and one for a wall that is not the product's JG1639, once its proof
/// held. The paths of version 27, `/v1/walls/{wall}/...`, are deprecated and served as they were; the contract's `deprecated` lists them.
/// A key's place answers its `product`. The usage answer folds the wall's own rows and its product's, from its environment's database.
/// A wall holds one token key: a second `POST` of `token-keys` is refused JG1821 (defects.md row 128). Its settings change by
/// `POST /v1/products/{product}/walls/{wall}/token-keys/{publishable}/settings`, signed under `Asked` 35, whose body is the settings whole.
/// Version 28 also adds `POST /v1/products/{product}/walls/{wall}/webhooks/{endpoint}/enable`, signed under `Asked` 17 with the empty
/// object as its body, which enables an endpoint again after 20 failed attempts in a row disabled it (ADR 0014; founder, 2026-12-15:
/// "B, user may enable webhook after fixing"); an endpoint the wall does not hold is refused JG1640 (an addition).
/// Version 33 lets a key's `limit` in the telemetry answers be null, which it is when the front's settings state no limit of requests a
/// second for the key's environment (founder, 2026-12-30: "no number. a dev can setup if needed. but we don't give."); a front that states
/// one answers its number as before. A client of version 32 reads a number there and refuses the null.
/// Version 32 adds the report root changes (all additions): kind readback `required`, `unique`, kind ordered unique keys, rule `form`, step names and
/// structured `fields`; an act answer's `started` unit ids, `first` delivery marker and repeated refusal `count`, `firstTime`, `lastTime`, `actor`;
/// key metadata name, reason, developer, tag and role in key answers; and the `json` wire field kind.
/// Version 31 states the answer of an act and of a founding, and shows a refused one with the words of the unit that owns its code (`says`
/// and `next`, null for a code whose unit writes none), the `units` it names and what to change of each (`suggestions`); a deploy's
/// `refused` holds the same words and suggestions, and an act's outcome and a row of the deploys list the words (ADR 0005 section 5; all
/// additions). It also shows the end of a kind (design.md 4.7; all additions): a deploy's body may say `ends_kinds`, that its caller signs the
/// steps `deprecate` and `keep`, which are asked of no other caller; a deploy's answer names in `kind_ends` the kinds its file leaves out and
/// those that end; a kind of the kinds answers its `end`; and an act's body may take a step of a kind's end, `kind_end`, an object of `kind`
/// and `step`, which is `deprecated`, `kept` or `ends_at` with a time in microseconds. A body without it is stored, hashed and replayed as
/// it was. And it shows every update of a wall's kinds with its tag and its reason (design.md 4.7; all additions): `updates` on a row of the
/// deploys list and of the acts list and `update` on a version of a kind; the deploys list names the kinds that `retired`, and lists the acts
/// that only take a step of a kind's end, with no `carried`; and a deploy's body states its `reason`, which every step is signed with. A body
/// that states none is served, and its acts say that none was stated.
pub const CONTRACT_VERSION: i64 = 33;
