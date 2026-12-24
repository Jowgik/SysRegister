// The wire form of every request (crates/front/src/wire.rs, route.rs): each route's method and path, each body built from one
// declaration, and the hashes a read, a second factor and a platform request sign. The routes are made from docs/contract.json
// (`routes`, ./routes.ts); the client builds every path from them, and the contract test reads the front's `GET /v1/contract` against them.

import { Received } from "./claim.js";
import { Id } from "./id.js";
import { Domain, field, leaf } from "./leaf.js";
import { toBase64 } from "./octets.js";
import { routes } from "./routes.js";
import { READ_TAG } from "./tags.js";

/** The version of the routes' contract this SDK is written against (crates/contract/src/lib.rs `CONTRACT_VERSION`): the SDK's one place for it. */
export const CONTRACT_VERSION = 28;

/** The product's `GET /v1/contract` answers a version other than the one this SDK is written against (`CONTRACT_VERSION`). */
export class ContractVersionMismatch extends Error {
  constructor(readonly held: number, readonly served: number) {
    super(`the SDK is written against contract version ${held} and the product serves contract version ${served}`);
    this.name = "ContractVersionMismatch";
  }
}

/** The version the product serves, when it is the one this SDK is written against; any other is a `ContractVersionMismatch`. */
export function contractVersionHeld(served: number): number {
  if (served !== CONTRACT_VERSION) {
    throw new ContractVersionMismatch(CONTRACT_VERSION, served);
  }
  return served;
}

/** The header a read or a platform request carries its proof in. */
export const PROOF_HEADER = "jowgik-proof";

/** The one query a route takes: the organization whose products are listed. */
export const ORGANIZATION = "organization";

export interface Route {
  readonly name: string;
  readonly method: "GET" | "POST";
  /** The path, each id the route names written `{name}`, as the contract shows it. */
  readonly path: string;
}

/** Every route of the front, in the contract's order: made from docs/contract.json (./routes.ts, sdk/python/scripts/routes.py). */
export { routes };

/** The header a request of a product's path names its product in (contract 28): the id the path names, and the front refuses another (JG1638). */
export const PRODUCT_HEADER = "x-sreg-product";

/** What a wall's path begins with in contract 28, and what contract 27 began it with, which the front still serves (docs/contract.json `deprecated`). */
const UNDER_PRODUCT = "/v1/products/{product}/walls/{wall}/";
const UNDER_WALL = "/v1/walls/{wall}/";

/** The path of a route with the ids it names filled in. A wall whose product the ids do not name (one founded alone, which is of no
 * product, or one a front of contract 27 placed) is named by the path contract 27 gave it. */
export function pathOf(route: Route, ids: { readonly [name: string]: string }): string {
  let path = route.path.startsWith(UNDER_PRODUCT) && ids["product"] === undefined ? UNDER_WALL + route.path.slice(UNDER_PRODUCT.length) : route.path;
  for (const [name, id] of Object.entries(ids)) {
    path = path.replace(`{${name}}`, id);
  }
  return path;
}

/** The product header of a request to `target`: the product its path names, or none for a path under no product. */
export function productHeader(target: string): { readonly [name: string]: string } {
  const segments = target.split("/");
  const product = segments[3];
  return segments[1] === "v1" && segments[2] === "products" && product !== undefined ? { [PRODUCT_HEADER]: product } : {};
}

/** The environment a wall belongs to (ADR 0005 section 3): its name on the wire is its case's name in lower case. */
export type Environment = "sandbox" | "live";

/** What a signed read asks, each by its own number in the read's hash (`Asked`). */
export enum Asked {
  Facts = 1,
  Outcome = 2,
  Replay = 3,
  Members = 4,
  Versions = 5,
  Units = 6,
  Kinds = 7,
  Heads = 8,
  Declaring = 9,
  /** GET /v1/walls/{wall}/usage: the wall's usage meters (crates/contract/src/wire.rs Asked::Usage, the next number after Query). */
  Usage = 15,
  Acts = 16,
  Webhooks = 17,
  ReadinessRuns = 18,
  Exports = 19,
  Verify = 20,
}

/** The one query of the read of a kind's units: the kind's name (crates/front/src/route.rs `KIND`). */
export const KIND = "kind";

const FACTOR_TAG = "jowgik.front.factor.1";
const PLATFORM_TAG = "jowgik.front.platform.1";

/** The hash a read's claim signs: the read tag, what it asks and the id it asks of (`Asked::hash`). */
export function readHash(asked: Asked, target: Id): Uint8Array {
  return leaf(Domain.Command, [field.text(READ_TAG), field.int(BigInt(asked)), field.id(target)]);
}

/** The hash a read of a name signs: the read tag, what it asks, the id and the name, so a read signed for one name is no read of another (`Asked::named`). */
export function readNamedHash(asked: Asked, target: Id, name: string): Uint8Array {
  return leaf(Domain.Command, [field.text(READ_TAG), field.int(BigInt(asked)), field.id(target), field.text(name)]);
}

/** The hash a read of a commit's number signs: the read tag, what it asks, the wall and the number, so a read signed for one number is no read of another (`Asked::numbered`). */
export function readNumberedHash(asked: Asked, target: Id, number: bigint): Uint8Array {
  return leaf(Domain.Command, [field.text(READ_TAG), field.int(BigInt(asked)), field.id(target), field.int(number)]);
}

/** The hash the portal signs for a second factor passed at `at` microseconds, for an act on `wall` (`Factor::hash`). */
export function factorHash(organization: Id, at: bigint): Uint8Array {
  return leaf(Domain.Command, [field.text(FACTOR_TAG), field.id(organization), field.int(at)]);
}

/** The hash the portal signs for a platform request: its method, its path with its query, and its body's bytes (`request_hash`). */
export function requestHash(method: string, target: string, body: Uint8Array): Uint8Array {
  return leaf(Domain.Command, [field.text(PLATFORM_TAG), field.text(method), field.text(target), field.bytes(body)]);
}

/** The routes of a wall's operations (contract 16) and what each asks in its proof's hash: the one pairing, as the front pairs each route with its `Asked` (crates/serve/src/lib.rs `Parsed::read`, each route's `ops::signed_received`). */
export const operationsAsked = {
  actsOf: Asked.Acts,
  webhooks: Asked.Webhooks,
  addWebhook: Asked.Webhooks,
  readinessRuns: Asked.ReadinessRuns,
  addReadinessRun: Asked.ReadinessRuns,
  exports: Asked.Exports,
  verify: Asked.Verify,
} as const satisfies { [name in keyof typeof routes]?: Asked };

/** A route of a wall's operations, by its name in `routes`. */
export type OperationsRoute = keyof typeof operationsAsked;

/** The hash a wall operation's proof signs (`Asked::request`): the read tag, what the route asks, the wall, the route's method, the
 * exact target and the body's exact bytes. The front hashes a GET's path with its query and a POST's path alone
 * (crates/serve/src/lib.rs `Parsed::read`), and a GET's body is empty bytes. */
export function operationHash(name: OperationsRoute, wall: Id, target: string, body: Uint8Array): Uint8Array {
  return leaf(Domain.Command, [field.text(READ_TAG), field.int(BigInt(operationsAsked[name])), field.id(wall), field.text(routes[name].method), field.text(target), field.bytes(body)]);
}

/** A read's or an act's proof on the wire: the claim's ids, the key, the signature and the claim's custom key when it names one (`ProofBody`). Its wall is the path's. */
export interface ProofBody {
  readonly id: string;
  readonly origin: string;
  readonly agent: string;
  readonly action: string;
  readonly key: string;
  readonly signature: string;
  readonly custom?: string;
}

export function proofBody(received: Received): ProofBody {
  const base: ProofBody = {
    id: received.claim.id,
    origin: received.claim.origin,
    agent: received.claim.agent,
    action: received.claim.action,
    key: received.key,
    signature: toBase64(received.signature),
  };
  if (received.claim.custom.case === "key") {
    return { ...base, custom: received.claim.custom.text };
  }
  return base;
}

/** A wall's first key on the wire: its origin, id, agent and public bytes (`KeyBody`). */
export interface KeyBody {
  readonly origin: string;
  readonly id: string;
  readonly agent: string;
  readonly public: string;
}

/** `POST /v1/walls`: the body that asks the engine to issue an organization. */
export interface IssueBody {
  readonly environment: Environment;
}

/** `POST /v1/walls/{wall}/founding`: the creation act, base64 of its stored bytes, with the organization's first key, and from contract 13 the environment the organization was issued in, so a front that restarted after the issue still takes it up. A body without it is contract 12's. */
export interface CreationBody {
  readonly command: string;
  readonly key: KeyBody;
  readonly environment?: Environment;
}

/** `POST /v1/walls/{wall}/acts`: a signed command, base64 of its stored bytes. */
export interface ActBody {
  readonly command: string;
}

/** `POST /v1/walls/{wall}/acts` in the developer's own form: the body's exact text, the hash its claim signs, and the proof (`BodyActBody`). */
export interface BodyActBody {
  readonly body: string;
  readonly hash: string;
  readonly proof: ProofBody;
}

/** The portal's word that a second factor was passed at `at` microseconds, for a live key's act. */
export interface FactorBody {
  readonly at: number;
  readonly proof: ProofBody;
}

/** `POST /v1/walls/{wall}/acts` for a live key's act: the command and the portal's second factor. */
export interface FactoredActBody extends ActBody {
  readonly second_factor: FactorBody;
}

/** `POST /v1/walls/{wall}/reads`. */
export interface ReadBody {
  readonly unit: string;
  readonly proof: ProofBody;
}

/** `POST /v1/platform/developer`. */
export interface StartBody {
  readonly account: string;
  readonly organization: string;
  readonly carried?: CarriedBody;
}

/** The ids a developer's start carries: both are sent, or the front refuses the body. */
export interface CarriedBody {
  readonly developer?: string;
  readonly organization?: string;
}

/** An organization the engine issued and its creation, on the wire (the front's `WallBody`; its field is the front's `wall`). */
export interface OrganizationBody {
  readonly wall: string;
  readonly command: string;
  readonly key: KeyBody;
}

/** A wall a product or a member founds: a developer who sends no command and no key has the front found it with the product's keeper. */
export interface WallBody {
  readonly wall: string;
  readonly command?: string;
  readonly key?: KeyBody;
}

/** `POST /v1/platform/products`. */
export interface ProductBody {
  readonly developer: string;
  readonly organization: string;
  readonly name: string;
  readonly project?: WallBody;
  readonly product?: string;
  readonly live?: WallBody;
  readonly sandbox?: WallBody;
  readonly second_factor?: FactorBody;
}

/** `POST /v1/platform/products/{product}/live`. */
export interface LiveBody {
  readonly developer: string;
  readonly live: WallBody;
  readonly second_factor?: FactorBody;
}

/** `POST /v1/platform/products/{product}/members`. */
export interface MemberBody {
  readonly developer: string;
  readonly sandbox: WallBody;
}

/** `POST /v1/platform/products/{product}/keys`: a new secret key of the product's keyholder. */
export interface NewKeyBody {
  readonly developer: string;
  readonly environment: "sandbox" | "production";
  readonly second_factor?: FactorBody;
}

/** `POST /v1/walls/{wall}/webhooks` (crates/serve/src/ops.rs `WebhookBody`). */
export interface WebhookBody {
  readonly url: string;
}

/**
 * `POST /v1/walls/{wall}/readiness-runs` (crates/serve/src/ops.rs `ReadinessBody`): the kind version measured, from 1, and from
 * contract 19 `suiteExit`, the exit status of the product's own suite run against the sandbox, which readiness check 6 reads (0
 * passes). Left out, check 6 fails as not measured.
 */
export interface ReadinessBody {
  readonly version: number;
  readonly suiteExit?: number;
}

/** `POST /v1/walls/{wall}/exports`: the front takes only the empty object (crates/serve/src/ops.rs `export_add`). */
export type ExportBody = { readonly [name: string]: never };

/** What `POST /v1/walls/{wall}/verify` checks: a record or an act (crates/serve/src/ops.rs `verify_add`). */
export type VerifySubject = "record" | "act";

/** `POST /v1/walls/{wall}/verify` (crates/serve/src/ops.rs `VerifyBody`). */
export interface VerifyBody {
  readonly kind: VerifySubject;
  readonly id: string;
}

/** `POST /v1/platform/products/{product}/keys/{key}/end`: the developer ends one of the product's keys. */
export interface EndKeyBody {
  readonly developer: string;
}

/** `POST /v1/platform/products/{product}/delete` (contract 17, ADR 0011; crates/serve/src/keeper.rs `DeleteBody`): the developer who orders the delete, the owner of the product's organization. */
export interface DeleteBody {
  readonly developer: string;
}
