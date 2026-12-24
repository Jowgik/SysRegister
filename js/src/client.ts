// The typed client: one function per front route (ADR 0005 section 5; crates/front/src/route.rs), typed requests and answers. A
// signed route takes the `Signer` that signs it as claim.rs signs: no bearer token, no second proof path. Every answer is read by
// its fields (`Fields`), a refusal is a `SregRefusal` and an answer that is not the contract's is a `WireError`.

import pkg from "../package.json" with { type: "json" };
import { KindDeclaring, kindDeclaringOf, SignedHead, signedHeadOf } from "./anchored.js";
import { bodyHash, bodyOperation, DeveloperBody } from "./body.js";
import { Claim, Custom, Received, signClaim, Signer } from "./claim.js";
import { actionOf, Operation, SignedCommand } from "./command.js";
import { DeployAnswer, deployAnswerOf } from "./deploy.js";
import { DeployBody, lookedHash, NamedActRequest, NamedReadRequest, placeHash, writtenHash } from "./developer.js";
import { KeyPlace, keyPlaceOf } from "./place.js";
import { QUERY, queryHash } from "./query.js";
import { SecretKey } from "./secretkey.js";
import { causeOf, checkedCode, DefinitionsPlace, SregRefusal, SregTransportError, RefusalCase, RefusalCause } from "./errors.js";
import { NamedUnit, namedUnitOf, Translated, translatedOf } from "./named.js";
import { HEADER, JSON_MEDIA, STATUS } from "./http.js";
import { Id, issueId, parseId } from "./id.js";
import type { Why } from "./jowgik.js";
import { Fields, Json, parseJson, WireError } from "./json.js";
import { COLD_START_DEFAULT_MS, MILLIS_PER_SECOND, WAKE_FIRST_WAIT_MS, WAKE_HINT_MOST_SECONDS, WAKE_HINT_SECONDS } from "./limits.js";
import {
  KindUnits,
  kindUnitsOf,
  NodeMembers,
  nodeMembersOf,
  UnitFacts,
  unitFactsOf,
  UnitVersions,
  unitVersionsOf,
  OrganizationKinds,
  organizationKindsOf,
} from "./reads.js";
import { fromBase64, toBase64, utf8 } from "./octets.js";
import {
  ActsFilter,
  ActsList,
  actsListOf,
  actsQuery,
  ExportMade,
  exportMadeOf,
  ReadinessRun,
  readinessRunOf,
  ReadinessRuns,
  readinessRunsOf,
  Verified,
  verifiedOf,
  Webhook,
  webhookOf,
  Webhooks,
  webhooksOf,
} from "./ops.js";
import {
  ActBody,
  Asked,
  BodyActBody,
  contractVersionHeld,
  Environment,
  ExportBody,
  operationHash,
  OperationsRoute,
  ReadinessBody,
  VerifyBody,
  VerifySubject,
  WebhookBody,
  FactoredActBody,
  factorHash,
  FactorBody,
  IssueBody,
  CreationBody,
  DeleteBody,
  KIND,
  MemberBody,
  ORGANIZATION,
  pathOf,
  PROOF_HEADER,
  ProductBody,
  productHeader,
  proofBody,
  readHash,
  readNamedHash,
  readNumberedHash,
  ReadBody,
  requestHash,
  Route,
  routes,
  StartBody,
} from "./wire.js";

/** An act the engine applied: its transaction and its time in microseconds. */
export interface Applied {
  readonly transaction: Id;
  readonly time: bigint;
}

/** An organization's creation, applied, with the name of its first key (`jk_key_test_` or `jk_key_live_` and 24 letters). */
export interface Created extends Applied {
  readonly keyName: string;
}

/** An organization the engine issued, not yet created. */
export interface IssuedOrganization {
  readonly organization: Id;
  readonly environment: Environment;
}

/** A transaction as the record holds it, with the trigger and the agent that made it. `code` is the refusal's code, null for an applied act. */
export interface TransactionOutcome {
  readonly transaction: Id;
  readonly outcome: "applied" | "refused";
  readonly code: string | null;
  readonly reason: string;
  readonly time: bigint;
  readonly trigger: Id;
  readonly agent: Id;
  readonly action: Id;
}

/** One difference a replay found between the stored record and the record run again. */
export interface Finding {
  readonly act: Id;
  readonly sequence: number;
  readonly difference: Json;
}

export interface Replay {
  readonly organization: Id;
  readonly acts: number;
  readonly findings: readonly Finding[];
}

/** The ids a portal names in its claims on the platform organization (`GET /v1/platform`). */
export interface PlatformIds {
  readonly organization: Id;
  readonly origin: Id;
  readonly agent: Id;
  readonly action: Id;
  readonly key: Id;
}

export interface DeveloperStarted {
  readonly developer: Id;
  readonly organization: Id;
  readonly membership: Id;
}

export interface ProductMade {
  readonly product: Id;
  readonly name: string;
  readonly projectOrganization: Id;
  readonly liveOrganization: Id;
  readonly sandboxOrganization: Id;
  readonly creations: { readonly project: Id; readonly live: Id; readonly sandbox: Id };
}

export interface MemberAdded {
  readonly product: Id;
  readonly developer: Id;
  readonly sandboxOrganization: Id;
  readonly creation: Id;
}

/** The answer of a product's delete (crates/serve/src/keeper.rs `DeleteAnswer`): the product, which the record holds closed. */
export interface ProductDeleted {
  readonly product: Id;
  readonly state: "closed";
}

/** A fact of a product's record: the value as its stored bytes in base64, or that the unit states none. */
export type StatedFact = { readonly case: "stated"; readonly bytes: Uint8Array } | { readonly case: "unstated" };

export interface ProductListed {
  readonly product: Id;
  readonly name: StatedFact;
  readonly projectOrganization: StatedFact;
  readonly liveOrganization: StatedFact;
}

export interface ProductList {
  readonly organization: Id;
  readonly products: readonly ProductListed[];
}

/** The routes' contract as the front shows it, read by field. */
export interface Contract {
  readonly version: number;
  readonly routes: readonly Json[];
  readonly proof: Json;
}

interface Sent {
  readonly status: number;
  readonly fields: Fields;
}

/** The `user-agent` header of every request the SDK sends to the front, by which the front's telemetry names the client
 * (crates/serve/src/telemetry/client.rs): the SDK and the package's one version (package.json `version`). */
export const USER_AGENT = "sysregister-typescript/" + pkg.version;

/** The variable that names the whole wait for a paused product to wake, in milliseconds. */
const COLD_START_VARIABLE = "SREG_COLD_START_MS";

/** Node's variables, none in a browser: `process` is read through `globalThis` because the browser build has no type of it. */
const ENVIRONMENT = (globalThis as { process?: { env?: { readonly [name: string]: string | undefined } } }).process?.env;
const CONFIGURED_COLD_START = ENVIRONMENT === undefined ? undefined : ENVIRONMENT[COLD_START_VARIABLE];

/** The default total wait for a paused product to wake, in milliseconds (SREG_COLD_START_MS overrides it). */
export const COLD_START_MS = CONFIGURED_COLD_START === undefined ? COLD_START_DEFAULT_MS : Number(CONFIGURED_COLD_START);

/** What the gate answers, with 403, to a signed ask of a paused product. */
const WAKING_ANSWER = '{"refused":"unproven"}';

/** The one fetch of the SDK: a connection failure is a transport error, and the gate's waking answers (403 unproven, 503 with Retry-After) are retried until the product wakes or the cap passes. The unsigned contract read wakes a paused product because the gate refuses a place ask there; it is sent once, plainly, before the first retry. */
export async function fetchWithWake(url: string, init: RequestInit, method: string, target: string, wake = true, coldStartMs = COLD_START_MS): Promise<{ status: number; text: string }> {
  const started = Date.now();
  let warmed = false;
  let step = 0;
  for (;;) {
    let reply: Response;
    try {
      reply = await fetch(url, init);
    } catch (failure) {
      throw new SregTransportError(method, target, failure instanceof Error ? failure : new Error("the connection failed"));
    }
    const text = await reply.text();
    const retryAfter = reply.headers.get(HEADER.retryAfter);
    const hint = wakeDelaySeconds(reply.status, text, retryAfter);
    if (!wake || hint === null) {
      return { status: reply.status, text };
    }
    if (reply.status === STATUS.forbidden && !warmed) {
      warmed = true;
      if (url.endsWith(target)) {
        const { method: warmMethod, path } = routes.contract;
        try {
          await fetchWithWake(url.slice(0, url.length - target.length) + path, { method: warmMethod, headers: { [HEADER.userAgent]: USER_AGENT } }, warmMethod, path, false);
        } catch (failure) {
          // the warm read failing leaves the next retry to answer for the product
        }
      }
      continue;
    }
    const elapsed = Date.now() - started;
    if (elapsed >= coldStartMs) {
      throw new SregTransportError(method, target, new Error("the product did not wake within " + elapsed + " ms: the gate answered " + reply.status));
    }
    const remaining = coldStartMs - elapsed;
    const hintMs = hint * MILLIS_PER_SECOND;
    const backoff = Math.min(WAKE_FIRST_WAIT_MS * 2 ** step, remaining);
    const waitMs = reply.status === STATUS.unavailable && retryAfter !== null ? hintMs : Math.max(backoff, hintMs);
    step += 1;
    await sleep(Math.min(waitMs, remaining));
  }
}

/** Seconds to wait before the one retry of a waking product's answer, or null when the answer is not the gate's wake answer. */
export function wakeDelaySeconds(status: number, text: string, retryAfter: string | null): number | null {
  if (status === STATUS.unavailable && retryAfter !== null) {
    const seconds = Number(retryAfter);
    return Number.isFinite(seconds) && seconds > 0 ? Math.min(seconds, WAKE_HINT_MOST_SECONDS) : WAKE_HINT_SECONDS;
  }
  if (status === STATUS.forbidden && text.trim() === WAKING_ANSWER) {
    return WAKE_HINT_SECONDS;
  }
  return null;
}

function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

export class Front {
  readonly #base: string;
  readonly #coldStartMs: number;
  /** The product of each wall a key's place named (`place`): a wall is of one product for good. */
  readonly #products = new Map<string, string>();

  /** A client of the front at `baseUrl`, such as `http://127.0.0.1:8080`; `coldStartMs` caps the wait for a paused product to wake. */
  constructor(baseUrl: string, coldStartMs: number = COLD_START_MS) {
    this.#base = baseUrl.endsWith("/") ? baseUrl.slice(0, -1) : baseUrl;
    this.#coldStartMs = coldStartMs;
  }

  /** The path of `route` with `ids` filled in, under the product of the wall they name when a key's place named it. */
  #pathOf(route: Route, ids: { readonly [name: string]: string }): string {
    const wall = ids["wall"];
    const product = wall === undefined ? undefined : this.#products.get(wall);
    return pathOf(route, product === undefined ? ids : { product, ...ids });
  }

  async #send(route: Route, target: string, headers: { [name: string]: string }, body: string | null): Promise<Sent> {
    const init: RequestInit = { method: route.method, headers: { [HEADER.contentType]: JSON_MEDIA, [HEADER.userAgent]: USER_AGENT, ...productHeader(target), ...headers } };
    if (body !== null) {
      init.body = body;
    }
    const answer = await fetchWithWake(`${this.#base}${target}`, init, route.method, target, true, this.#coldStartMs);
    return { status: answer.status, fields: new Fields(`${route.method} ${target}`, parseJson(answer.text)) };
  }

  /** A 200 answer's fields, or the refusal a non-200 answer is. */
  async #answered(route: Route, target: string, headers: { [name: string]: string }, body: string | null): Promise<Fields> {
    const sent = await this.#send(route, target, headers, body);
    if (sent.status === STATUS.ok) {
      return sent.fields;
    }
    throw refusalOf(sent);
  }

  /** `POST /v1/walls/{wall}/sign-in`: signs an app user in with the token key `body.publishable`, the ID token `body.token` and the device's public key; `origin` is the page's Origin header, none when the request names none. */
  async signIn(
    wall: Id,
    body: { readonly publishable: string; readonly token: string; readonly public: string },
    origin: string | null,
  ): Promise<{ readonly wall: Id; readonly agent: Id; readonly origin: Id; readonly key: Id }> {
    const headers: { [name: string]: string } = origin === null ? {} : { [HEADER.origin]: origin };
    const fields = await this.#answered(routes.signIn, this.#pathOf(routes.signIn, { wall }), headers, JSON.stringify(body));
    return { wall: parseId(fields.text("wall")), agent: parseId(fields.text("agent")), origin: parseId(fields.text("origin")), key: parseId(fields.text("key")) };
  }

  /** `GET /v1/contract`: the routes and their shapes, versioned. */
  async contract(): Promise<Contract> {
    const fields = await this.#answered(routes.contract, this.#pathOf(routes.contract, {}), {}, null);
    const list = fields.list("routes");
    return { version: fields.number("version"), routes: list.map((each) => each.toJson()), proof: fields.object("proof").toJson() };
  }

  /** `GET /v1/contract`, held to the SDK's version: a product serving another version is a `ContractVersionMismatch`. */
  async checkedContract(): Promise<Contract> {
    const contract = await this.contract();
    contractVersionHeld(contract.version);
    return contract;
  }

  /** `POST /v1/walls`: on the portal's order (its proof over the request, as every platform request's), the engine issues an organization of this environment, which its first agent's creation act names. */
  async issueOrganization(portal: Signer, environment: Environment): Promise<IssuedOrganization> {
    const body: IssueBody = { environment };
    const fields = await this.#portal(routes.organizations, this.#pathOf(routes.organizations, {}), portal, JSON.stringify(body));
    return { organization: parseId(fields.text("wall")), environment: environmentOf(fields.text("environment")) };
  }

  /** `POST /v1/walls/{wall}/founding`: on the portal's order (its proof over the request, as every platform request's), the organization created with its first key and its creation act. With `environment`, the one `issueOrganization` answered, the body is contract 13's and a front that paused or restarted after the issue still creates it; without it, the body is contract 12's and only the front that issued the organization creates it. */
  async createOrganization(portal: Signer, organization: Id, creation: CreationBody, environment?: Environment): Promise<Created> {
    const body: CreationBody = environment === undefined ? creation : { ...creation, environment };
    const fields = await this.#portal(routes.creation, this.#pathOf(routes.creation, { wall: organization }), portal, JSON.stringify(body));
    return { ...applied(fields), keyName: fields.text("key") };
  }

  /** `POST /v1/walls/{wall}/acts`: a signed command applied by the organization's writer. */
  async act(organization: Id, command: SignedCommand): Promise<Applied> {
    const body: ActBody = { command: toBase64(command.bytes) };
    return applied(await this.#answered(routes.acts, this.#pathOf(routes.acts, { wall: organization }), {}, JSON.stringify(body)));
  }

  /** `POST /v1/walls/{wall}/acts` in the developer's own form: the body as JSON text, its hash signed by `signer` under the action of the operations it does, under `why.idempotencyKey` when given. */
  async actBody(signer: Signer, body: DeveloperBody, why: Why): Promise<Applied> {
    return this.actText(signer, JSON.stringify(body), bodyOperation(body), why);
  }

  /** `POST /v1/walls/{wall}/acts` for a body whose exact text is given: its hash signed by `signer` under the action of `operation`, the operation or mixed operations the body calls. With `why.idempotencyKey`, the claim carries it as its custom key. The reason signed is the text's; `why.reason` is not read here. */
  async actText(signer: Signer, text: string, operation: Operation | readonly Operation[], why: Why): Promise<Applied> {
    const hash = bodyHash(text);
    const place = signer.place;
    const custom: Custom = why.idempotencyKey === undefined ? { case: "absent" } : { case: "key", text: why.idempotencyKey };
    const claim: Claim = { organization: place.organization, id: issueId(), origin: place.origin, agent: place.agent, action: actionOf(operation), payload: hash, custom };
    const sent: BodyActBody = { body: text, hash: toBase64(hash), proof: proofBody(signClaim(signer.key, place.keyId, claim)) };
    return applied(await this.#answered(routes.acts, this.#pathOf(routes.acts, { wall: place.organization }), {}, JSON.stringify(sent)));
  }

  /** `POST /v1/walls/{wall}/deploy`: the project's definitions moved toward an environment's wall; the answer of a call that applied an act the engine refused is a 409 that holds the answer, and is read as one. */
  async deploy(project: Id, body: DeployBody): Promise<DeployAnswer> {
    const route = routes.deploy;
    const target = this.#pathOf(route, { wall: project });
    const sent = await this.#send(route, target, {}, JSON.stringify(body));
    if (sent.status === STATUS.ok || (sent.status === STATUS.conflict && !sent.fields.has("code"))) {
      return deployAnswerOf(sent.fields);
    }
    throw refusalOf(sent);
  }

  /** `GET /v1/keys/{key}/place`: where `secret`'s key signs, proven by `signer`, the key on its project wall under any agent and action (the front proves the key as the claim's own agent). */
  async place(signer: Signer, secret: SecretKey): Promise<KeyPlace> {
    const route = routes.place;
    const fields = await this.#signedGet(route, this.#pathOf(route, { key: secret.id }), signer, placeHash(secret.id));
    const place = keyPlaceOf(fields, secret);
    // A front of contract 27 names no product: its walls are asked for by their own paths, as that contract has them.
    if (fields.has("product")) {
      const product = parseId(fields.text("product"));
      this.#products.set(place.project.wall, product);
      if (place.environmentWall !== null) {
        this.#products.set(place.environmentWall.wall, product);
      }
    }
    return place;
  }

  /** `POST /v1/walls/{wall}/acts/named`: a body written with names turned into the body the engine reads, by a proof `signer` signs over the text. */
  async translate(signer: Signer, project: Id, text: string): Promise<Translated> {
    const route = routes.namedAct;
    const wall = signer.place.organization;
    const body: NamedActRequest = { project, body: text, proof: proofBody(signer.proof(writtenHash(wall, text))) };
    return translatedOf(await this.#answered(route, this.#pathOf(route, { wall }), {}, JSON.stringify(body)));
  }

  /** `POST /v1/walls/{wall}/units/{unit}/named`: a unit read by the fact names asked, by a proof `signer` signs over the unit and the names. */
  async namedUnit(signer: Signer, project: Id, unit: Id, names: readonly string[]): Promise<NamedUnit> {
    const route = routes.namedUnit;
    const wall = signer.place.organization;
    const body: NamedReadRequest = { project, names, proof: proofBody(signer.proof(lookedHash(unit, names))) };
    return namedUnitOf(await this.#answered(route, this.#pathOf(route, { wall, unit }), {}, JSON.stringify(body)));
  }

  /** `POST /v1/walls/{wall}/acts` for a live key's act: the command with the portal's word that a second factor was passed. */
  async actFactored(organization: Id, command: SignedCommand, factor: { readonly at: bigint; readonly proof: Received }): Promise<Applied> {
    const second: FactorBody = { at: Number(factor.at), proof: proofBody(factor.proof) };
    const body: FactoredActBody = { command: toBase64(command.bytes), second_factor: second };
    return applied(await this.#answered(routes.acts, this.#pathOf(routes.acts, { wall: organization }), {}, JSON.stringify(body)));
  }

  /** `POST /v1/walls/{wall}/reads`: the facts a unit holds now, by a read `signer` signs. */
  async readFacts(signer: Signer, unit: Id): Promise<UnitFacts> {
    const body: ReadBody = { unit, proof: proofBody(signer.proof(readHash(Asked.Facts, unit))) };
    const wall = signer.place.organization;
    return unitFactsOf(await this.#answered(routes.reads, this.#pathOf(routes.reads, { wall }), {}, JSON.stringify(body)));
  }

  /** `GET /v1/walls/{wall}/outcomes/{transaction}`: the transaction's outcome as the record holds it, by a read `signer` signs. */
  async outcome(signer: Signer, transaction: Id): Promise<TransactionOutcome> {
    const wall = signer.place.organization;
    const fields = await this.#signedGet(routes.outcome, this.#pathOf(routes.outcome, { wall, transaction }), signer, readHash(Asked.Outcome, transaction));
    const outcome = fields.text("outcome");
    if (outcome !== "applied" && outcome !== "refused") {
      throw new WireError(fields.where, `outcome ${JSON.stringify(outcome)} is neither applied nor refused`);
    }
    return {
      transaction: parseId(fields.text("transaction")),
      outcome,
      code: fields.isNull("code") ? null : checkedCode(fields.text("code"), fields.where),
      reason: fields.text("reason"),
      time: BigInt(fields.number("time")),
      trigger: parseId(fields.text("trigger")),
      agent: parseId(fields.text("agent")),
      action: parseId(fields.text("action")),
    };
  }

  /** `GET /v1/walls/{wall}/replay`: every stored act of the wall run again, each difference named, by a read `signer` signs. */
  async replay(signer: Signer): Promise<Replay> {
    const wall = signer.place.organization;
    const fields = await this.#signedGet(routes.replay, this.#pathOf(routes.replay, { wall }), signer, readHash(Asked.Replay, wall));
    return {
      organization: parseId(fields.text("wall")),
      acts: fields.number("acts"),
      findings: fields.list("findings").map((each) => ({ act: parseId(each.text("act")), sequence: each.number("sequence"), difference: each.object("difference").toJson() })),
    };
  }

  /** A signed read of a wall by a GET: the proof of `hash` in the header, the answer's fields. */
  async #signedGet(route: Route, target: string, signer: Signer, hash: Uint8Array): Promise<Fields> {
    const header = JSON.stringify(proofBody(signer.proof(hash)));
    return this.#answered(route, target, { [PROOF_HEADER]: header }, null);
  }

  /** `GET /v1/walls/{wall}/nodes/{node}/members`: the members of a node, each with every row that joined or left it. */
  async nodeMembers(signer: Signer, node: Id): Promise<NodeMembers> {
    const wall = signer.place.organization;
    return nodeMembersOf(await this.#signedGet(routes.nodeMembers, this.#pathOf(routes.nodeMembers, { wall, node }), signer, readHash(Asked.Members, node)));
  }

  /** `GET /v1/walls/{wall}/units?kind={name}`: the units of a kind, each with the kind and version it is pinned to. */
  async unitsOf(signer: Signer, kind: string): Promise<KindUnits> {
    const wall = signer.place.organization;
    const target = `${this.#pathOf(routes.unitsOf, { wall })}?${KIND}=${encodeURIComponent(kind)}`;
    return kindUnitsOf(await this.#signedGet(routes.unitsOf, target, signer, readNamedHash(Asked.Units, wall, kind)));
  }

  /** `GET /v1/walls/{wall}/units?kind={name}&query={json}`: one page of a kind's units held to the query whose exact JSON text is `text`, signed over that text. */
  async unitsQueried(signer: Signer, kind: string, text: string): Promise<Fields> {
    const wall = signer.place.organization;
    const target = `${this.#pathOf(routes.unitsOf, { wall })}?${KIND}=${encodeURIComponent(kind)}&${QUERY}=${encodeURIComponent(text)}`;
    return this.#signedGet(routes.unitsOf, target, signer, queryHash(wall, kind, text));
  }

  /** `GET /v1/walls/{wall}/units/{unit}/versions`: every version of a unit, with its transaction, time and facts. */
  async unitVersions(signer: Signer, unit: Id): Promise<UnitVersions> {
    const wall = signer.place.organization;
    return unitVersionsOf(await this.#signedGet(routes.unitVersions, this.#pathOf(routes.unitVersions, { wall, unit }), signer, readHash(Asked.Versions, unit)));
  }

  /** `GET /v1/walls/{wall}/kinds`: each kind version in force, with its class, body and declaring transaction. */
  async kinds(signer: Signer): Promise<OrganizationKinds> {
    const wall = signer.place.organization;
    return organizationKindsOf(await this.#signedGet(routes.kinds, this.#pathOf(routes.kinds, { wall }), signer, readHash(Asked.Kinds, wall)));
  }

  /** `GET /v1/walls/{wall}/heads/{number}`: the sealer's signed head of the organization at the commit's number (from 1), by a read `signer` signs over that number. */
  async head(signer: Signer, number: bigint): Promise<SignedHead> {
    const wall = signer.place.organization;
    return signedHeadOf(await this.#signedGet(routes.heads, this.#pathOf(routes.heads, { wall, number: number.toString() }), signer, readNumberedHash(Asked.Heads, wall, number)));
  }

  /** `GET /v1/walls/{wall}/kinds/{kind}/declaring`: the act that carried the kind's version in force, as the organization sealed it, by a read `signer` signs over the kind's name. */
  async kindDeclaring(signer: Signer, kind: string): Promise<KindDeclaring> {
    const wall = signer.place.organization;
    const target = this.#pathOf(routes.kindDeclaring, { wall, kind: encodeURIComponent(kind) });
    return kindDeclaringOf(await this.#signedGet(routes.kindDeclaring, target, signer, readNamedHash(Asked.Declaring, wall, kind)));
  }

  /** A wall operation (contract 16): `signer`'s proof over `operationHash` of the route, the wall, the target and the body's exact
   * bytes (empty for a GET), in the `jowgik-proof` header, the body sent as the same text it was hashed from. */
  async #operation(name: OperationsRoute, target: string, signer: Signer, body: string | null): Promise<Fields> {
    const hash = operationHash(name, signer.place.organization, target, utf8(body === null ? "" : body));
    const header = JSON.stringify(proofBody(signer.proof(hash)));
    return this.#answered(routes[name], target, { [PROOF_HEADER]: header }, body);
  }

  /** `GET /v1/walls/{wall}/acts`: the wall's acts in sealed order, each accepted or refused with its code and words, narrowed by `filter` (`{}` for every act). */
  async actsOf(signer: Signer, filter: ActsFilter): Promise<ActsList> {
    const path = this.#pathOf(routes.actsOf, { wall: signer.place.organization });
    const query = actsQuery(filter);
    const target = query === null ? path : `${path}?${query}`;
    return actsListOf(await this.#operation("actsOf", target, signer, null));
  }

  /** `GET /v1/walls/{wall}/webhooks`: the wall's webhook endpoints with their recorded deliveries. */
  async webhooks(signer: Signer): Promise<Webhooks> {
    return webhooksOf(await this.#operation("webhooks", this.#pathOf(routes.webhooks, { wall: signer.place.organization }), signer, null));
  }

  /** `POST /v1/walls/{wall}/webhooks`: an endpoint added to the wall at `url`, its signing key id made by the front. */
  async addWebhook(signer: Signer, url: string): Promise<Webhook> {
    const body: WebhookBody = { url };
    return webhookOf(await this.#operation("addWebhook", this.#pathOf(routes.addWebhook, { wall: signer.place.organization }), signer, JSON.stringify(body)));
  }

  /** `GET /v1/walls/{wall}/readiness-runs`: the wall's readiness runs, in the order recorded. */
  async readinessRuns(signer: Signer): Promise<ReadinessRuns> {
    return readinessRunsOf(await this.#operation("readinessRuns", this.#pathOf(routes.readinessRuns, { wall: signer.place.organization }), signer, null));
  }

  /**
   * `POST /v1/walls/{wall}/readiness-runs`: one run measuring kind version `version` (from 1) on a sandbox wall. `suiteExit` is the
   * exit status of the product's own suite run against the sandbox (contract 19, check 6: 0 passes); left out, check 6 fails as not
   * measured.
   */
  async addReadinessRun(signer: Signer, version: number, suiteExit?: number): Promise<ReadinessRun> {
    const body: ReadinessBody = suiteExit === undefined ? { version } : { version, suiteExit };
    return readinessRunOf(await this.#operation("addReadinessRun", this.#pathOf(routes.addReadinessRun, { wall: signer.place.organization }), signer, JSON.stringify(body)));
  }

  /** `POST /v1/walls/{wall}/exports`: the wall's export to plain Postgres. The front of contract 17 refuses it with JG1595, a `SregRefusal`. */
  async exportWall(signer: Signer): Promise<ExportMade> {
    const body: ExportBody = {};
    return exportMadeOf(await this.#operation("exports", this.#pathOf(routes.exports, { wall: signer.place.organization }), signer, JSON.stringify(body)));
  }

  /** `POST /v1/walls/{wall}/verify`: the record or act `id` checked against the wall's sealed head. */
  async verify(signer: Signer, kind: VerifySubject, id: Id): Promise<Verified> {
    const body: VerifyBody = { kind, id };
    return verifiedOf(await this.#operation("verify", this.#pathOf(routes.verify, { wall: signer.place.organization }), signer, JSON.stringify(body)));
  }

  /** `GET /v1/platform`: the ids a portal names in its claims on the platform wall. */
  async platform(): Promise<PlatformIds> {
    const fields = await this.#answered(routes.platform, this.#pathOf(routes.platform, {}), {}, null);
    return {
      organization: parseId(fields.text("wall")),
      origin: parseId(fields.text("origin")),
      agent: parseId(fields.text("agent")),
      action: parseId(fields.text("action")),
      key: parseId(fields.text("key")),
    };
  }

  /** A platform request: the portal's proof over its method, its path with its query and its body's bytes, in the `jowgik-proof` header. */
  async #portal(route: Route, target: string, portal: Signer, body: string | null): Promise<Fields> {
    const hash = requestHash(route.method, target, utf8(body === null ? "" : body));
    const header = JSON.stringify(proofBody(portal.proof(hash)));
    return this.#answered(route, target, { [PROOF_HEADER]: header }, body);
  }

  /** `POST /v1/platform/developer`: a verified developer names their organization. */
  async startDeveloper(portal: Signer, start: StartBody): Promise<DeveloperStarted> {
    const fields = await this.#portal(routes.developer, this.#pathOf(routes.developer, {}), portal, JSON.stringify(start));
    return { developer: parseId(fields.text("developer")), organization: parseId(fields.text("organization")), membership: parseId(fields.text("membership")) };
  }

  /** `POST /v1/platform/products`: a product with its project organization, live organization and the caller's sandbox organization. */
  async addProduct(portal: Signer, product: ProductBody): Promise<ProductMade> {
    const fields = await this.#portal(routes.products, this.#pathOf(routes.products, {}), portal, JSON.stringify(product));
    const created = fields.object("foundings");
    return {
      product: parseId(fields.text("product")),
      name: fields.text("name"),
      projectOrganization: parseId(fields.text("project_wall")),
      liveOrganization: parseId(fields.text("live_wall")),
      sandboxOrganization: parseId(fields.text("sandbox_wall")),
      creations: { project: parseId(created.text("project")), live: parseId(created.text("live")), sandbox: parseId(created.text("sandbox")) },
    };
  }

  /** `GET /v1/platform/products?organization={id}`: every product the organization holds. */
  async productsOf(portal: Signer, organization: Id): Promise<ProductList> {
    const target = `${this.#pathOf(routes.productsOf, {})}?${ORGANIZATION}=${organization}`;
    const fields = await this.#portal(routes.productsOf, target, portal, null);
    return {
      organization: parseId(fields.text("organization")),
      products: fields.list("products").map((each) => ({
        product: parseId(each.text("product")),
        name: statedFact(each.object("name")),
        projectOrganization: statedFact(each.object("project_wall")),
        liveOrganization: statedFact(each.object("live_wall")),
      })),
    };
  }

  /** `POST /v1/platform/products/{product}/members`: a developer joins a product and their sandbox is founded. */
  async addMember(portal: Signer, product: Id, member: MemberBody): Promise<MemberAdded> {
    const fields = await this.#portal(routes.members, this.#pathOf(routes.members, { product }), portal, JSON.stringify(member));
    return { product: parseId(fields.text("product")), developer: parseId(fields.text("developer")), sandboxOrganization: parseId(fields.text("sandbox_wall")), creation: parseId(fields.text("founding")) };
  }

  /** `POST /v1/platform/products/{product}/delete` (contract 17, ADR 0011): the owner of the product's organization closes the product and
   * every key of its walls ends (JG409 after); its walls are kept. A developer who is not the owner is refused JG1576, a product closing or
   * closed is refused JG1577 by the key, live wall and member routes, and a product with a wall founded by the developer's own key JG1578
   * before any act. A delete sent again answers the same. */
  async deleteProduct(portal: Signer, product: Id, body: DeleteBody): Promise<ProductDeleted> {
    const fields = await this.#portal(routes.delete, this.#pathOf(routes.delete, { product }), portal, JSON.stringify(body));
    const state = fields.text("state");
    if (state !== "closed") {
      throw new WireError(fields.where, `a 200 answer whose state is ${JSON.stringify(state)}, not closed`);
    }
    return { product: parseId(fields.text("product")), state };
  }
}

/** The proof of a second factor, as the portal signs it: the hash of a factor passed at `at` for an act on `organization`. */
export function factorProof(portal: Signer, organization: Id, at: bigint): { readonly at: bigint; readonly proof: Received } {
  return { at, proof: portal.proof(factorHash(organization, at)) };
}

function applied(fields: Fields): Applied {
  const outcome = fields.text("outcome");
  if (outcome !== "applied") {
    throw new WireError(fields.where, `a 200 answer whose outcome is ${JSON.stringify(outcome)}, not applied`);
  }
  return { transaction: parseId(fields.text("transaction")), time: BigInt(fields.number("time")) };
}

function environmentOf(text: string): Environment {
  if (text === "sandbox" || text === "live") {
    return text;
  }
  throw new WireError("environment", `${JSON.stringify(text)} is neither sandbox nor live`);
}

function statedFact(fields: Fields): StatedFact {
  if (fields.has("stated")) {
    return { case: "stated", bytes: fromBase64(fields.text("stated")) };
  }
  if (fields.boolean("unstated")) {
    return { case: "unstated" };
  }
  throw new WireError(fields.where, "neither stated nor unstated");
}

/** The refusal a non-200 answer is: the code, the status, and for an act the engine decided, the transaction. */
function refusalOf(sent: Sent): SregRefusal {
  const { fields, status } = sent;
  if (!fields.has("outcome")) {
    const words = fields.has("says") ? { says: fields.text("says"), next: fields.text("next") } : null;
    const cause: RefusalCause = fields.has("cause") ? causeOf(fields.object("cause")) : { case: "none" };
    const place: DefinitionsPlace = fields.has("line") ? { case: "at", line: fields.number("line"), field: fields.text("field") } : { case: "none" };
    return new SregRefusal(checkedCode(fields.text("code"), fields.where), status, { case: "front" }, words, cause, place);
  }
  const outcome = fields.text("outcome");
  const code = checkedCode(fields.text("code"), fields.where);
  let came: RefusalCase;
  switch (outcome) {
    case "unproven":
      came = { case: "unproven" };
      break;
    case "refused":
      came = { case: "refused", transaction: parseId(fields.text("transaction")), time: BigInt(fields.number("time")) };
      break;
    case "repeated":
      came = { case: "repeated", first: parseId(fields.text("transaction")), time: BigInt(fields.number("time")) };
      break;
    default:
      throw new WireError(fields.where, `outcome ${JSON.stringify(outcome)} is none the front names`);
  }
  return new SregRefusal(code, status, came);
}
