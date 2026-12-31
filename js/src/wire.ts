// The wire form of every request (crates/front/src/wire.rs, route.rs): each route's method and path, and the hashes a read, a second
// factor and a platform request sign. The routes and the bodies' types are made from docs/contract.json (`routes`, ./routes.ts;
// ./bodies.ts); the client builds every path from them, and the contract test reads the front's `GET /v1/contract` against them.

import type { ProofBody } from "./bodies.js";
import { Received } from "./claim.js";
import { Id } from "./id.js";
import { Domain, field, leaf } from "./leaf.js";
import { toBase64 } from "./octets.js";
import { routes } from "./routes.js";
import { READ_TAG } from "./tags.js";

/** The version of the routes' contract this SDK is written against (crates/contract/src/lib.rs `CONTRACT_VERSION`): the SDK's one place for it. */
export const CONTRACT_VERSION = 33;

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
  Telemetry = 21,
  UnitCounts = 22,
  UnitNodes = 24,
  Grants = 25,
  KindVersions = 26,
  Statement = 27,
  AsOf = 28,
  Dated = 29,
  AgentKeys = 34,
  TokenKeys = 35,
  Graph = 36,
  EffectReserve = 37,
  EffectConfirm = 38,
  EffectRelease = 39,
  EffectReconcile = 40,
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

/** The name of a route of the front, as `routes` is made from docs/contract.json. */
type RouteName = keyof typeof routes;

/** The routes under `/v1/platform`, told by their generated path: none is a wall's operation. */
type PlatformRoute = { [name in RouteName]: (typeof routes)[name]["path"] extends `/v1/platform${string}` ? name : never }[RouteName];

/** Holds each name to a route outside the platform's, so a name the contract no longer has does not compile. */
type OffPlatform<name extends Exclude<RouteName, PlatformRoute>> = name;

/** The other routes whose request is not signed by `operationHash`: each has its own hash, a proof in its body, or no proof. */
type NotOperation = OffPlatform<
  | "contract" | "organizations" | "creation" | "acts" | "reads" | "outcome" | "replay" | "deploy" | "namedAct" | "namedUnit"
  | "nodeMembers" | "unitsOf" | "unitVersions" | "kinds" | "heads" | "kindDeclaring" | "place" | "usage" | "signIn"
>;

/** The routes of a wall's operations (contract 16) and what each asks in its proof's hash: the one pairing, as the front pairs each route with its `Asked` (crates/serve/src/lib.rs `Parsed::read`, each route's `ops::signed_received`). Every generated route that is neither the platform's nor a `NotOperation` has to be here, so a new one does not compile until it is placed. */
export const operationsAsked = {
  actsOf: Asked.Acts,
  webhooks: Asked.Webhooks,
  addWebhook: Asked.Webhooks,
  enableWebhook: Asked.Webhooks,
  addTokenKey: Asked.TokenKeys,
  tokenKeys: Asked.TokenKeys,
  tokenKeySettings: Asked.TokenKeys,
  readinessRuns: Asked.ReadinessRuns,
  addReadinessRun: Asked.ReadinessRuns,
  exports: Asked.Exports,
  verify: Asked.Verify,
  reserveEffect: Asked.EffectReserve,
  confirmEffect: Asked.EffectConfirm,
  releaseEffect: Asked.EffectRelease,
  reconcileEffect: Asked.EffectReconcile,
  unitCounts: Asked.UnitCounts,
  actCounts: Asked.Acts,
  exportDump: Asked.Exports,
  deploys: Asked.Acts,
  telemetry: Asked.Telemetry,
  agentKeys: Asked.AgentKeys,
  unitNodes: Asked.UnitNodes,
  grants: Asked.Grants,
  kindVersions: Asked.KindVersions,
  statement: Asked.Statement,
  asOf: Asked.AsOf,
  dated: Asked.Dated,
  graph: Asked.Graph,
} as const satisfies { [name in Exclude<RouteName, PlatformRoute | NotOperation>]: Asked };

/** A route of a wall's operations, by its name in `routes`. */
export type OperationsRoute = keyof typeof operationsAsked;

/** The hash a wall operation's proof signs (`Asked::request`): the read tag, what the route asks, the wall, the route's method, the
 * exact target and the body's exact bytes. The front hashes a GET's path with its query and a POST's path alone
 * (crates/serve/src/lib.rs `Parsed::read`), and a GET's body is empty bytes. */
export function operationHash(name: OperationsRoute, wall: Id, target: string, body: Uint8Array): Uint8Array {
  return leaf(Domain.Command, [field.text(READ_TAG), field.int(BigInt(operationsAsked[name])), field.id(wall), field.text(routes[name].method), field.text(target), field.bytes(body)]);
}

/** The proof of `received` as a body or the proof header carries it, its fields in the one order the SDK sends them. */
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
