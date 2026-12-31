// The typed client: one function per front route (ADR 0005 section 5; crates/front/src/route.rs), typed requests and answers. A
// signed route takes the `Signer` that signs it as claim.rs signs: no bearer token, no second proof path. An answer the contract shows a
// schema of is read by its reader in answers.ts, made from the contract; the others are read here by their fields (`Fields`). A refusal is
// a `SregRefusal` and an answer that is not the contract's is a `WireError`.

import pkg from "../package.json" with { type: "json" };
import {
  ActAnswer,
  actAnswerOf,
  ActsList,
  actsListOf,
  DeployAnswer,
  deployAnswerOf,
  DeveloperInvited,
  developerInvitedOf,
  EffectAnswerBody,
  effectAnswerBodyOf,
  ExportMade,
  exportMadeOf,
  KindDeclaring,
  kindDeclaringOf,
  IssuedKey,
  issuedKeyOf,
  KeyList,
  keyListOf,
  KindUnits,
  kindUnitsOf,
  ListedKey,
  listedKeyOf,
  MemberRemoved,
  memberRemovedOf,
  NamedUnit,
  namedUnitOf,
  NodeMembers,
  nodeMembersOf,
  OrganizationKinds,
  organizationKindsOf,
  PlatformOperations,
  platformOperationsOf,
  ProductDeleted,
  productDeletedOf,
  ProductRenamed,
  productRenamedOf,
  ProductRestored,
  productRestoredOf,
  ProductRolledBack,
  productRolledBackOf,
  ProductStopped,
  productStoppedOf,
  ReadinessRun,
  readinessRunOf,
  ReadinessRuns,
  readinessRunsOf,
  SignedHead,
  signedHeadOf,
  SignInAnswer,
  signInAnswerOf,
  Suggestion,
  Telemetry,
  telemetryOf,
  TokenKey,
  tokenKeyOf,
  TokenKeys,
  tokenKeysOf,
  TransactionOutcome,
  transactionOutcomeOf,
  UnitVersions,
  unitVersionsOf,
  Verified,
  verifiedOf,
  Webhook,
  webhookOf,
  Webhooks,
  webhooksOf,
} from "./answers.js";
import type {
  ActBody,
  AddTokenKeyBody,
  AdminDeleteProductBody,
  AdminRestoreProductBody,
  AdminRollbackProductBody,
  AdminStopProductBody,
  BodyActBody,
  CreationBody,
  DeleteBody,
  DeployBody,
  EffectBody,
  EnableWebhookBody,
  EndKeyBody,
  Environment,
  ExportBody,
  FactorBody,
  FactoredActBody,
  InvitedDeveloperBody,
  IssueBody,
  LiveBody,
  MemberBody,
  NamedActRequest,
  NamedReadRequest,
  NewKeyBody,
  ProductBody,
  ReadBody,
  ReadinessBody,
  RemoveMemberBody,
  RenameProductBody,
  RestoreProductBody,
  SignInBody,
  StartBody,
  StopProductBody,
  TokenKeySettingsBody,
  VerifyBody,
  VerifySubject,
  WebhookBody,
} from "./bodies.js";
import { bodyHash, bodyOperation, DeveloperBody } from "./body.js";
import { Claim, Custom, Received, signClaim, Signer } from "./claim.js";
import { actionOf, Operation, SignedCommand } from "./command.js";
import { lookedHash, placeHash, writtenHash } from "./developer.js";
import { KeyPlace, keyPlaceOf } from "./place.js";
import { QUERY, queryHash } from "./query.js";
import { SecretKey } from "./secretkey.js";
import { causeOf, checkedCode, DefinitionsPlace, SregRefusal, SregTransportError, RefusalCase, RefusalCause, RefusalHistory } from "./errors.js";
import { idOf, idsOf } from "./answer_reads.js";
import { GraphAnswer, graphAnswerOf, GraphQuery } from "./graph.js";
import { Translated, translatedOf } from "./named.js";
import { HEADER, JSON_MEDIA, STATUS, GATEWAY_STATUSES } from "./http.js";
import type { Held } from "./exactjson.js";
import { Id, issueId } from "./id.js";
import type { Why } from "./jowgik.js";
import { Fields, Json, parseAnswer, WireError } from "./json.js";
import { COLD_START_DEFAULT_MS, MILLIS_PER_SECOND, WAKE_FIRST_WAIT_MS, WAKE_HINT_MOST_SECONDS, WAKE_HINT_SECONDS } from "./limits.js";
import { UnitFacts, unitFactsOf } from "./reads.js";
import { WallReads } from "./reads_wall.js";
import { fromBase64, toBase64, utf8 } from "./octets.js";
import { ActsFilter, actsQuery } from "./ops.js";
import { OperationsWindow, operationsQuery } from "./platform_routes.js";
import {
  Asked,
  contractVersionHeld,
  operationHash,
  OperationsRoute,
  factorHash,
  KIND,
  ORGANIZATION,
  pathOf,
  PROOF_HEADER,
  productHeader,
  proofBody,
  readHash,
  readNamedHash,
  readNumberedHash,
  requestHash,
  Route,
  routes,
} from "./wire.js";

/** An act the engine applied: its transaction, its time in microseconds, the units it made a version of and the units it started. */
export interface Applied {
  readonly transaction: Id;
  readonly time: bigint;
  /** A unit the applied act made a version of. */
  readonly units: readonly Id[];
  /** A unit the applied act started, so a start's id comes from the act's answer with no unit list. */
  readonly started: readonly Id[];
  /** True when this is the first answer to the act's ask, false for a replay; null from a front of an older contract, which names no marker. */
  readonly first: boolean | null;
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

/** A product made: each organization and its creation's transaction, null for one the request did not create. A product recorded with no `project` has none. */
export interface ProductMade {
  readonly product: Id;
  readonly name: string;
  readonly projectOrganization: Id | null;
  readonly liveOrganization: Id | null;
  readonly sandboxOrganization: Id | null;
  readonly creations: { readonly project: Id | null; readonly live: Id | null; readonly sandbox: Id | null };
}

/** A product's live organization, with its creation's transaction. */
export interface LiveAdded {
  readonly product: Id;
  readonly liveOrganization: Id;
  readonly creation: Id;
}

export interface MemberAdded {
  readonly product: Id;
  readonly developer: Id;
  readonly sandboxOrganization: Id;
  readonly creation: Id;
  /** The sandbox key the front made for the developer who joined, its secret in this answer and no other; null when the join made none. */
  readonly key: IssuedKey | null;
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

/** The JSON an answer holds. A non-200 body that is not JSON is a SregTransportError that carries the HTTP status; so is a gateway or redirect status whose body holds no refusal code or outcome. A 200 body that is not JSON stays a WireError. */
export function answerHeld(method: string, target: string, status: number, text: string): Held {
  let held: Held;
  try {
    held = parseAnswer(text);
  } catch (failure) {
    if (failure instanceof WireError) {
      if (status === STATUS.ok) {
        throw failure;
      }
      throw new SregTransportError(method, target, failure, status);
    }
    throw failure;
  }
  if (GATEWAY_STATUSES.includes(status) && !contractAnswer(held)) {
    throw new SregTransportError(method, target, new Error("the body is not the contract's"), status);
  }
  return held;
}

/** Whether a JSON body is a refusal or an act answer the SDK can read, never a gateway's own page. */
function contractAnswer(held: Held): boolean {
  return typeof held === "object" && held !== null && !Array.isArray(held)
    && (Object.hasOwn(held, "code") || Object.hasOwn(held, "outcome") || Object.hasOwn(held, "refused"));
}

/** What a request was answered: the HTTP status and the answer's fields. */
export interface Sent {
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

/** The one fetch of the SDK: a connection failure is a transport error, and a gate's waking answer (503 with Retry-After) is retried until the product wakes or the cap passes. */
export async function fetchWithWake(url: string, init: RequestInit, method: string, target: string, wake = true, coldStartMs = COLD_START_MS): Promise<{ status: number; text: string }> {
  const started = Date.now();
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
    const elapsed = Date.now() - started;
    if (elapsed >= coldStartMs) {
      throw new SregTransportError(method, target, new Error("the product did not wake within " + elapsed + " ms: the gate answered " + reply.status), reply.status);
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
export function wakeDelaySeconds(status: number, _text: string, retryAfter: string | null): number | null {
  if (status === STATUS.unavailable && retryAfter !== null) {
    const seconds = Number(retryAfter);
    return Number.isFinite(seconds) && seconds > 0 ? Math.min(seconds, WAKE_HINT_MOST_SECONDS) : WAKE_HINT_SECONDS;
  }
  return null;
}

function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

export class Front extends WallReads {
  readonly #base: string;
  readonly #coldStartMs: number;
  /** The product of each wall a key's place named (`place`): a wall is of one product for good. */
  readonly #products = new Map<string, string>();

  /** A client of the front at `baseUrl`, such as `http://127.0.0.1:8080`; `coldStartMs` caps the wait for a paused product to wake. */
  constructor(baseUrl: string, coldStartMs: number = COLD_START_MS) {
    super();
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
    const init: RequestInit = { method: route.method, redirect: "manual", headers: { [HEADER.contentType]: JSON_MEDIA, [HEADER.userAgent]: USER_AGENT, ...productHeader(target), ...headers } };
    if (body !== null) {
      init.body = body;
    }
    const answer = await fetchWithWake(`${this.#base}${target}`, init, route.method, target, true, this.#coldStartMs);
    return { status: answer.status, fields: new Fields(`${route.method} ${target}`, answerHeld(route.method, target, answer.status, answer.text)) };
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
  async signIn(wall: Id, body: SignInBody, origin: string | null): Promise<SignInAnswer> {
    const headers: { [name: string]: string } = origin === null ? {} : { [HEADER.origin]: origin };
    return signInAnswerOf(await this.#answered(routes.signIn, this.#pathOf(routes.signIn, { wall }), headers, JSON.stringify(body)));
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
    return { organization: idOf(fields, "wall"), environment: environmentOf(fields.text("environment")) };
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

  /** `POST /v1/walls/{wall}/deploy`: the project's definitions moved toward an environment's wall. The front answers a step the engine refused with the deploy's answer, under the status of the step's own code; a refusal of the request itself is the body with a `code` at its top. The body tells them apart, never the status. */
  async deploy(project: Id, body: DeployBody): Promise<DeployAnswer> {
    const route = routes.deploy;
    const target = this.#pathOf(route, { wall: project });
    const sent = await this.#send(route, target, {}, JSON.stringify(body));
    if (sent.fields.has("code")) {
      throw refusalOf(sent);
    }
    return deployAnswerOf(sent.fields);
  }

  /** `GET /v1/keys/{key}/place`: where `secret`'s key signs, proven by `signer`, the key on its project wall under any agent and action (the front proves the key as the claim's own agent). */
  async place(signer: Signer, secret: SecretKey): Promise<KeyPlace> {
    const route = routes.place;
    const place = keyPlaceOf(await this.#signedGet(route, this.#pathOf(route, { key: secret.id }), signer, placeHash(secret.id)), secret);
    // A front of contract 27 names no product: its walls are asked for by their own paths, as that contract has them.
    if (place.product !== null) {
      this.#products.set(place.project.wall, place.product);
      if (place.environmentWall !== null) {
        this.#products.set(place.environmentWall.wall, place.product);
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
    return transactionOutcomeOf(await this.#signedGet(routes.outcome, this.#pathOf(routes.outcome, { wall, transaction }), signer, readHash(Asked.Outcome, transaction)));
  }

  /** `GET /v1/walls/{wall}/replay`: every stored act of the wall run again, each difference named, by a read `signer` signs. */
  async replay(signer: Signer): Promise<Replay> {
    const wall = signer.place.organization;
    const fields = await this.#signedGet(routes.replay, this.#pathOf(routes.replay, { wall }), signer, readHash(Asked.Replay, wall));
    return {
      organization: idOf(fields, "wall"),
      acts: fields.number("acts"),
      findings: fields.list("findings").map((each) => ({ act: idOf(each, "act"), sequence: each.number("sequence"), difference: each.object("difference").toJson() })),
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

  protected override wallPath(route: Route, ids: { readonly [name: string]: string }): string {
    return this.#pathOf(route, ids);
  }

  protected override wallGet(route: Route, target: string, signer: Signer, hash: Uint8Array): Promise<Fields> {
    return this.#signedGet(route, target, signer, hash);
  }

  protected override wallOperation(name: OperationsRoute, target: string, signer: Signer): Promise<Fields> {
    return this.#operation(name, target, signer, null);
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

  /** `POST /v1/walls/{wall}/graph` (ADR 0019): the query tree `query` read over the wall at one head, its answer in the tree's own shape. */
  async graph(signer: Signer, query: GraphQuery): Promise<GraphAnswer> {
    return graphAnswerOf(await this.#operation("graph", this.#pathOf(routes.graph, { wall: signer.place.organization }), signer, JSON.stringify(query)));
  }

  /** `POST /v1/walls/{wall}/effects/reserve`: one effect reserved under its stable operation key. */
  async reserveEffect(signer: Signer, key: string): Promise<EffectAnswerBody> {
    const body: EffectBody = { key };
    return effectAnswerBodyOf(await this.#operation("reserveEffect", this.#pathOf(routes.reserveEffect, { wall: signer.place.organization }), signer, JSON.stringify(body)));
  }

  /** `POST /v1/walls/{wall}/effects/confirm`: one reserved effect confirmed, issuing its applied permit. */
  async confirmEffect(signer: Signer, key: string): Promise<EffectAnswerBody> {
    const body: EffectBody = { key };
    return effectAnswerBodyOf(await this.#operation("confirmEffect", this.#pathOf(routes.confirmEffect, { wall: signer.place.organization }), signer, JSON.stringify(body)));
  }

  /** `POST /v1/walls/{wall}/effects/release`: one reserved effect released before confirmation. */
  async releaseEffect(signer: Signer, key: string): Promise<EffectAnswerBody> {
    const body: EffectBody = { key };
    return effectAnswerBodyOf(await this.#operation("releaseEffect", this.#pathOf(routes.releaseEffect, { wall: signer.place.organization }), signer, JSON.stringify(body)));
  }

  /** `POST /v1/walls/{wall}/effects/reconcile`: one unknown effect settled as reconciled. */
  async reconcileEffect(signer: Signer, key: string): Promise<EffectAnswerBody> {
    const body: EffectBody = { key };
    return effectAnswerBodyOf(await this.#operation("reconcileEffect", this.#pathOf(routes.reconcileEffect, { wall: signer.place.organization }), signer, JSON.stringify(body)));
  }

  /** `POST /v1/walls/{wall}/webhooks/{endpoint}/enable`: an endpoint disabled after its failed attempts enabled again; an enabled one answers the same. */
  async enableWebhook(signer: Signer, endpoint: Id): Promise<Webhook> {
    const body: EnableWebhookBody = {};
    const target = this.#pathOf(routes.enableWebhook, { wall: signer.place.organization, endpoint });
    return webhookOf(await this.#operation("enableWebhook", target, signer, JSON.stringify(body)));
  }

  /** `POST /v1/walls/{wall}/token-keys`: a token key made for the wall under the settings `body` holds; it signs nobody in until acts of the wall begin its key (`standing`). */
  async addTokenKey(signer: Signer, body: AddTokenKeyBody): Promise<TokenKey> {
    const target = this.#pathOf(routes.addTokenKey, { wall: signer.place.organization });
    return tokenKeyOf(await this.#operation("addTokenKey", target, signer, JSON.stringify(body)));
  }

  /** `GET /v1/walls/{wall}/token-keys`: the wall's token keys, each with its settings and whether it stands. */
  async tokenKeys(signer: Signer): Promise<TokenKeys> {
    return tokenKeysOf(await this.#operation("tokenKeys", this.#pathOf(routes.tokenKeys, { wall: signer.place.organization }), signer, null));
  }

  /** `POST /v1/walls/{wall}/token-keys/{publishable}/settings`: the token key the route names by its `publishable` id put under the settings `body` holds, whole. */
  async tokenKeySettings(signer: Signer, publishable: Id, body: TokenKeySettingsBody): Promise<TokenKey> {
    const target = this.#pathOf(routes.tokenKeySettings, { wall: signer.place.organization, publishable });
    return tokenKeyOf(await this.#operation("tokenKeySettings", target, signer, JSON.stringify(body)));
  }

  /** `GET /v1/platform/telemetry`: the requests the front counted, wall by wall, on the portal's order. */
  async platformTelemetry(portal: Signer): Promise<Telemetry> {
    return telemetryOf(await this.#portal(routes.platformTelemetry, this.#pathOf(routes.platformTelemetry, {}), portal, null));
  }

  /** `GET /v1/platform/operations`: one page of the acts of every environment over `window`, on the portal's order; the next page's `after` is this one's `next`. */
  async platformOperations(portal: Signer, window: OperationsWindow): Promise<PlatformOperations> {
    const path = this.#pathOf(routes.platformOperations, {});
    const query = operationsQuery(window);
    const target = query === null ? path : `${path}?${query}`;
    return platformOperationsOf(await this.#portal(routes.platformOperations, target, portal, null));
  }

  /** `GET /v1/platform`: the ids a portal names in its claims on the platform wall. */
  async platform(): Promise<PlatformIds> {
    const fields = await this.#answered(routes.platform, this.#pathOf(routes.platform, {}), {}, null);
    return {
      organization: idOf(fields, "wall"),
      origin: idOf(fields, "origin"),
      agent: idOf(fields, "agent"),
      action: idOf(fields, "action"),
      key: idOf(fields, "key"),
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
    return { developer: idOf(fields, "developer"), organization: idOf(fields, "organization"), membership: idOf(fields, "membership") };
  }

  /** `POST /v1/platform/products`: a product with its project organization, live organization and the caller's sandbox organization. */
  async addProduct(portal: Signer, product: ProductBody): Promise<ProductMade> {
    const fields = await this.#portal(routes.products, this.#pathOf(routes.products, {}), portal, JSON.stringify(product));
    const created = fields.object("foundings");
    return {
      product: idOf(fields, "product"),
      name: fields.text("name"),
      projectOrganization: fields.nullable("project_wall", idOf),
      liveOrganization: fields.nullable("live_wall", idOf),
      sandboxOrganization: fields.nullable("sandbox_wall", idOf),
      creations: { project: created.nullable("project", idOf), live: created.nullable("live", idOf), sandbox: created.nullable("sandbox", idOf) },
    };
  }

  /** `GET /v1/platform/products?organization={id}`: every product the organization holds. */
  async productsOf(portal: Signer, organization: Id): Promise<ProductList> {
    const target = `${this.#pathOf(routes.productsOf, {})}?${ORGANIZATION}=${organization}`;
    const fields = await this.#portal(routes.productsOf, target, portal, null);
    return {
      organization: idOf(fields, "organization"),
      products: fields.list("products").map((each) => ({
        product: idOf(each, "product"),
        name: statedFact(each.object("name")),
        projectOrganization: statedFact(each.object("project_wall")),
        liveOrganization: statedFact(each.object("live_wall")),
      })),
    };
  }

  /** `POST /v1/platform/products/{product}/live`: the live organization of a product made without one, on the order of `body.developer`; sent with its id alone, the front creates it. */
  async addLive(portal: Signer, product: Id, body: LiveBody): Promise<LiveAdded> {
    const fields = await this.#portal(routes.live, this.#pathOf(routes.live, { product }), portal, JSON.stringify(body));
    return { product: idOf(fields, "product"), liveOrganization: idOf(fields, "live_wall"), creation: idOf(fields, "founding") };
  }

  /** `POST /v1/platform/products/{product}/members`: a developer joins a product and their sandbox is founded. */
  async addMember(portal: Signer, product: Id, member: MemberBody): Promise<MemberAdded> {
    const fields = await this.#portal(routes.members, this.#pathOf(routes.members, { product }), portal, JSON.stringify(member));
    return {
      product: idOf(fields, "product"),
      developer: idOf(fields, "developer"),
      sandboxOrganization: idOf(fields, "sandbox_wall"),
      creation: idOf(fields, "founding"),
      key: fields.optional("key", (joined, name) => issuedKeyOf(joined.object(name))),
    };
  }

  /** `POST /v1/platform/products/{product}/delete` (contract 17, ADR 0011): the owner of the product's organization closes the product and
   * every key of its walls ends (JG409 after); its walls are kept. A developer who is not the owner is refused JG1576, a product closing or
   * closed is refused JG1577 by the key, live wall and member routes, and a product with a wall founded by the developer's own key JG1578
   * before any act. A delete sent again answers the same. */
  async deleteProduct(portal: Signer, product: Id, body: DeleteBody): Promise<ProductDeleted> {
    return productDeletedOf(await this.#portal(routes.delete, this.#pathOf(routes.delete, { product }), portal, JSON.stringify(body)));
  }

  /** `POST /v1/platform/products/{product}/keys`: a new secret key of `body.environment`, with its actor's name, reason, tag and role,
   * its secret in this answer and no other. The front records the metadata in the key's begin act, signs the key as its own agent and
   * grants that agent the operations its role permits. `text.take()` of the answer gives the secret's text once, to be saved. */
  async newKey(portal: Signer, product: Id, body: NewKeyBody): Promise<IssuedKey> {
    return issuedKeyOf(await this.#portal(routes.newKey, this.#pathOf(routes.newKey, { product }), portal, JSON.stringify(body)));
  }

  /** `GET /v1/platform/products/{product}/keys`: every key the product's project wall holds, standing or ended, with no secret. */
  async keysOf(portal: Signer, product: Id): Promise<KeyList> {
    return keyListOf(await this.#portal(routes.keysOf, this.#pathOf(routes.keysOf, { product }), portal, null));
  }

  /** `POST /v1/platform/products/{product}/keys/{key}/end`: the developer ends one of the product's keys. */
  async endKey(portal: Signer, product: Id, key: Id, body: EndKeyBody): Promise<ListedKey> {
    return listedKeyOf(await this.#portal(routes.endKey, this.#pathOf(routes.endKey, { product, key }), portal, JSON.stringify(body)));
  }

  /** `POST /v1/platform/organizations/{organization}/developers`: the person of `body.account` invited to the organization as its developer. */
  async inviteDeveloper(portal: Signer, organization: Id, body: InvitedDeveloperBody): Promise<DeveloperInvited> {
    return developerInvitedOf(await this.#portal(routes.invitedDeveloper, this.#pathOf(routes.invitedDeveloper, { organization }), portal, JSON.stringify(body)));
  }

  /** `POST /v1/platform/products/{product}/rename`: the product given the name `body.name`, on the order of `body.developer`. */
  async renameProduct(portal: Signer, product: Id, body: RenameProductBody): Promise<ProductRenamed> {
    return productRenamedOf(await this.#portal(routes.renameProduct, this.#pathOf(routes.renameProduct, { product }), portal, JSON.stringify(body)));
  }

  /** `POST /v1/platform/products/{product}/stop`: the product stopped, on the order of `body.developer`. */
  async stopProduct(portal: Signer, product: Id, body: StopProductBody): Promise<ProductStopped> {
    return productStoppedOf(await this.#portal(routes.stopProduct, this.#pathOf(routes.stopProduct, { product }), portal, JSON.stringify(body)));
  }

  /** `POST /v1/platform/products/{product}/restore`: the product active again, on the order of `body.developer`; its new keys' secrets are in this answer and no other. */
  async restoreProduct(portal: Signer, product: Id, body: RestoreProductBody): Promise<ProductRestored> {
    return productRestoredOf(await this.#portal(routes.restoreProduct, this.#pathOf(routes.restoreProduct, { product }), portal, JSON.stringify(body)));
  }

  /** `POST /v1/platform/products/{product}/members/{member}/remove`: the developer `member` removed from the product, on the order of `body.developer`. */
  async removeMember(portal: Signer, product: Id, member: Id, body: RemoveMemberBody): Promise<MemberRemoved> {
    return memberRemovedOf(await this.#portal(routes.removeMember, this.#pathOf(routes.removeMember, { product, member }), portal, JSON.stringify(body)));
  }

  /** `POST /v1/platform/products/{product}/admin/stop`: the product stopped on the order of the platform's administration, for `body.reason`. */
  async adminStopProduct(portal: Signer, product: Id, body: AdminStopProductBody): Promise<ProductStopped> {
    return productStoppedOf(await this.#portal(routes.adminStopProduct, this.#pathOf(routes.adminStopProduct, { product }), portal, JSON.stringify(body)));
  }

  /** `POST /v1/platform/products/{product}/admin/restore`: the product active again on the administration's order; its new keys' secrets are in this answer and no other. */
  async adminRestoreProduct(portal: Signer, product: Id, body: AdminRestoreProductBody): Promise<ProductRestored> {
    return productRestoredOf(await this.#portal(routes.adminRestoreProduct, this.#pathOf(routes.adminRestoreProduct, { product }), portal, JSON.stringify(body)));
  }

  /** `POST /v1/platform/products/{product}/admin/delete`: the product closed on the administration's order. */
  async adminDeleteProduct(portal: Signer, product: Id, body: AdminDeleteProductBody): Promise<ProductDeleted> {
    return productDeletedOf(await this.#portal(routes.adminDeleteProduct, this.#pathOf(routes.adminDeleteProduct, { product }), portal, JSON.stringify(body)));
  }

  /** `POST /v1/platform/products/{product}/admin/rollback`: the product's definitions rolled back on the administration's order, with how many kind moves were applied. */
  async adminRollbackProduct(portal: Signer, product: Id, body: AdminRollbackProductBody): Promise<ProductRolledBack> {
    return productRolledBackOf(await this.#portal(routes.adminRollbackProduct, this.#pathOf(routes.adminRollbackProduct, { product }), portal, JSON.stringify(body)));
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
  return {
    transaction: idOf(fields, "transaction"),
    time: BigInt(fields.number("time")),
    units: idsOf(fields, "units"),
    started: idsOf(fields, "started"),
    first: fields.optional("first", (answer, name) => answer.boolean(name)),
  };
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
export function refusalOf(sent: Sent): SregRefusal {
  const { fields, status } = sent;
  if (!fields.has("outcome")) {
    const words = fields.optional("says", (said, name) => ({ says: said.text(name), next: said.text("next") }));
    const cause: RefusalCause = fields.has("cause") ? causeOf(fields.object("cause")) : { case: "none" };
    const place: DefinitionsPlace = fields.has("line") ? { case: "at", line: fields.number("line"), field: fields.text("field") } : { case: "none" };
    return new SregRefusal(checkedCode(fields.text("code"), fields.where), status, { case: "front" }, words, cause, place);
  }
  switch (fields.text("outcome")) {
    case "refused":
    case "repeated":
    case "unproven":
      return actRefusal(actAnswerOf(fields), fields, status);
    default:
      throw unnamedOutcome(fields);
  }
}

/** The refusal an act's answer is, with the words of the unit that owns its code and the units and suggestions it names. */
function actRefusal(answer: ActAnswer, fields: Fields, status: number): SregRefusal {
  if (answer.case === "applied") {
    throw unnamedOutcome(fields);
  }
  const words = answer.says !== null && answer.next !== null ? { says: answer.says, next: answer.next } : null;
  const first = fields.optional("first", (marked, name) => marked.boolean(name));
  const history: RefusalHistory | null =
    fields.has("count") || fields.has("firstTime") || fields.has("lastTime") || fields.has("actor")
      ? {
          count: fields.optional("count", (counted, name) => counted.number(name)),
          firstTime: fields.optional("firstTime", (timed, name) => timed.whole(name)),
          lastTime: fields.optional("lastTime", (timed, name) => timed.whole(name)),
          actor: fields.optional("actor", idOf),
        }
      : null;
  const refusal = (came: RefusalCase, units: readonly Id[] | null, suggestions: readonly Suggestion[] | null, withFirst: boolean, withHistory: boolean): SregRefusal =>
    new SregRefusal(answer.code, status, came, words, { case: "none" }, { case: "none" }, units, suggestions, withFirst ? first : null, withHistory ? history : null);
  switch (answer.case) {
    case "unproven":
      return refusal({ case: "unproven" }, null, null, false, false);
    case "refused":
      return refusal({ case: "refused", transaction: answer.transaction, time: answer.time }, answer.units, answer.suggestions, true, false);
    case "repeated":
      return refusal({ case: "repeated", first: answer.transaction, time: answer.time }, answer.units, answer.suggestions, true, true);
  }
}

/** The error of an answer that is no 200 and whose outcome no refusal has. */
function unnamedOutcome(fields: Fields): WireError {
  return new WireError(fields.where, `outcome ${JSON.stringify(fields.text("outcome"))} is none the front names`);
}
