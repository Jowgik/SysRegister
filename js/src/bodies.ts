// Made by sdk/python/scripts/routes.py from docs/contract.json, the front's own answer to `GET /v1/contract`: never edited by hand.
// Written again by: python3 sdk/python/scripts/routes.py typescript-bodies > sdk/typescript/src/bodies.ts
// Every request body the contract shows a schema of. A field the contract lets a sender leave out is left out, never sent as null.

/** The environment a wall belongs to (ADR 0005 section 3): its name on the wire is its case's name in lower case. */
export type Environment = "sandbox" | "live";

/** The environment a deploy moves or a key is of, as the developer names it: the sandbox wall or the product's live wall. */
export type Target = "sandbox" | "production";

/** What `POST /v1/products/{product}/walls/{wall}/verify` checks: a record or an act. */
export type VerifySubject = "record" | "act";

/** Sent as `proof`, `project_proof`, `wall_proof`. A read's or an act's proof: the claim's ids, the key, the signature and the claim's custom key when it names one. Its wall is the path's. */
export interface ProofBody {
  readonly action: string;
  readonly agent: string;
  /** the claim's operation key, the engine operation identity of an act (independent of the trigger id `id`); left out when the claim names none */
  readonly custom?: string;
  readonly id: string;
  readonly key: string;
  readonly origin: string;
  /** the key's signature over the claim */
  readonly signature: string;
}

/** The body of `POST /v1/walls`. */
export interface IssueBody {
  /** an environment's name: sandbox or live */
  readonly environment: Environment;
}

/** Sent as `key`. */
export interface KeyBody {
  readonly agent: string;
  readonly id: string;
  readonly origin: string;
  /** the key's 32 public bytes */
  readonly public: string;
}

/** The body of `POST /v1/walls/{wall}/founding`. */
export interface CreationBody {
  /** the signed founding command's stored bytes */
  readonly command: string;
  /** the environment the wall was issued in, sandbox or live (contract 13); left out by a contract 12 body */
  readonly environment?: Environment;
  readonly key: KeyBody;
}

/** Sent as `second_factor`. The portal's word that a second factor was passed at `at`, for a live key's act. */
export interface FactorBody {
  /** microseconds */
  readonly at: number;
  readonly proof: ProofBody;
}

/** One form of the body of `POST /v1/products/{product}/walls/{wall}/acts`. */
export interface ActBody {
  /** the signed command's stored bytes */
  readonly command: string;
  readonly second_factor?: FactorBody;
}

/** `ActBody` with its `second_factor`, always sent. */
export interface FactoredActBody {
  /** the signed command's stored bytes */
  readonly command: string;
  readonly second_factor: FactorBody;
}

/** One form of the body of `POST /v1/products/{product}/walls/{wall}/acts`. */
export interface BodyActBody {
  /** the act's JSON body, exactly as signed */
  readonly body: string;
  /** the 32 bytes the claim signs: the hash of the body's exact bytes */
  readonly hash: string;
  readonly proof: ProofBody;
  readonly second_factor?: FactorBody;
}

/** The body of `POST /v1/products/{product}/walls/{wall}/reads`. */
export interface ReadBody {
  readonly proof: ProofBody;
  readonly unit: string;
}

/** Sent as `acts`. */
export interface DeployActBody {
  /** the signed command's stored bytes */
  readonly command: string;
  readonly wall: string;
}

/** The body of `POST /v1/products/{product}/walls/{wall}/deploy`. */
export interface DeployBody {
  readonly acts: readonly DeployActBody[];
  /** the definitions file's text */
  readonly definitions: string;
  /** true when the caller signs the deprecate and keep steps; left out or false, no such step is asked and the answer's left_out names the kinds */
  readonly ends_kinds?: boolean;
  /** the environment to move: sandbox or production */
  readonly environment: Target;
  readonly project_proof: ProofBody;
  /** why the developer deploys, which every step is signed with; null or left out by a caller written before it was asked, whose acts record that no reason was stated */
  readonly reason?: string;
  readonly wall: string;
  readonly wall_proof: ProofBody;
}

/** Sent as `carried`. Both ids are sent, or the front refuses the body. */
export interface CarriedBody {
  /** the developer's id, issued on the platform wall */
  readonly developer?: string;
  /** the organization's id, issued on the platform wall */
  readonly organization?: string;
}

/** The body of `POST /v1/platform/developer`. */
export interface StartBody {
  /** the developer's account at the portal */
  readonly account: string;
  readonly carried?: CarriedBody;
  /** the organization's name */
  readonly organization: string;
}

/** Sent as `live`, `project`, `sandbox`. A developer who sends no command and no key has the front found the wall with the product's keeper. */
export interface WallBody {
  /** the signed founding command's stored bytes; left out when the front founds the wall */
  readonly command?: string;
  readonly key?: KeyBody;
  readonly wall: string;
}

/** `WallBody` with its `command` and `key`, always sent. */
export interface OrganizationBody {
  /** the signed founding command's stored bytes; left out when the front founds the wall */
  readonly command: string;
  readonly key: KeyBody;
  readonly wall: string;
}

/** The body of `POST /v1/platform/products`. */
export interface ProductBody {
  readonly developer: string;
  readonly live?: WallBody;
  /** the product's name */
  readonly name: string;
  readonly organization: string;
  /** the product's id, issued on the platform wall */
  readonly product?: string;
  readonly project?: WallBody;
  readonly sandbox?: WallBody;
  readonly second_factor?: FactorBody;
}

/** The body of `POST /v1/platform/products/{product}/members`. */
export interface MemberBody {
  readonly developer: string;
  readonly sandbox: WallBody;
}

/** The body of `POST /v1/products/{product}/walls/{wall}/acts/named`. */
export interface NamedActRequest {
  /** the act's JSON body as the developer writes it: a fact names its attribute by `name`, and a start may leave out the version of its kind */
  readonly body: string;
  readonly project: string;
  readonly proof: ProofBody;
}

/** The body of `POST /v1/products/{product}/walls/{wall}/units/{unit}/named`. */
export interface NamedReadRequest {
  /** a fact's name */
  readonly names: readonly string[];
  readonly project: string;
  readonly proof: ProofBody;
}

/** The body of `POST /v1/platform/products/{product}/live`. */
export interface LiveBody {
  readonly developer: string;
  readonly live: WallBody;
  readonly second_factor?: FactorBody;
}

/** The body of `POST /v1/platform/products/{product}/keys`. */
export interface NewKeyBody {
  readonly developer: string;
  /** the key's environment: sandbox or production */
  readonly environment: Target;
  /** the key's name: its actor's name; required for a key made after keys carried metadata */
  readonly name?: string;
  /** why the key is made; required for a key made after keys carried metadata */
  readonly reason?: string;
  /** the key's role: read, write, read-write, deploy, admin, erase (never alone), or one of the developer's own */
  readonly role?: string;
  readonly second_factor?: FactorBody;
  /** the key's actor tag: person, agent, background work, service, or one of the developer's own */
  readonly tag?: string;
}

/** The body of `POST /v1/platform/products/{product}/keys/{key}/end`. */
export interface EndKeyBody {
  readonly developer: string;
}

/** The body of `POST /v1/platform/products/{product}/delete`. */
export interface DeleteBody {
  readonly developer: string;
}

/** The body of `POST /v1/products/{product}/walls/{wall}/webhooks`. */
export interface WebhookBody {
  /** the https address deliveries are posted to */
  readonly url: string;
}

/** The body of `POST /v1/products/{product}/walls/{wall}/webhooks/{endpoint}/enable`. */
export type EnableWebhookBody = { readonly [name: string]: never };

/** The body of `POST /v1/products/{product}/walls/{wall}/readiness-runs`. */
export interface ReadinessBody {
  /** the exit status of the product's own suite run against the sandbox, 0 when it passed (contract 19, readiness check 6); left out by a contract 18 body, and check 6 then fails as not measured */
  readonly suiteExit?: number;
  /** the kind version measured, from 1 */
  readonly version: number;
}

/** The body of `POST /v1/products/{product}/walls/{wall}/exports`. */
export type ExportBody = { readonly [name: string]: never };

/** The body of `POST /v1/products/{product}/walls/{wall}/verify`. */
export interface VerifyBody {
  readonly id: string;
  /** record or act */
  readonly kind: VerifySubject;
}

/** The body of `POST /v1/platform/organizations/{organization}/developers`. */
export interface InvitedDeveloperBody {
  /** the invited person's account at the portal */
  readonly account: string;
  /** the developer's id, issued on the platform wall */
  readonly developer?: string;
}

/** The body of `POST /v1/platform/products/{product}/rename`. */
export interface RenameProductBody {
  readonly developer: string;
  /** the product's new name */
  readonly name: string;
}

/** The body of `POST /v1/platform/products/{product}/stop`. */
export interface StopProductBody {
  readonly developer: string;
}

/** The body of `POST /v1/platform/products/{product}/restore`. */
export interface RestoreProductBody {
  readonly developer: string;
}

/** The body of `POST /v1/platform/products/{product}/admin/stop`. */
export interface AdminStopProductBody {
  /** the administrator who orders it, by the version 7 id the control plane's ledger records them under; left out by an admin console older than this field */
  readonly admin?: string;
  /** why the administration orders it: an admin's order or a policy violation */
  readonly reason: string;
}

/** The body of `POST /v1/platform/products/{product}/admin/restore`. */
export interface AdminRestoreProductBody {
  /** the administrator who orders it, by the version 7 id the control plane's ledger records them under; left out by an admin console older than this field */
  readonly admin?: string;
  /** why the administration orders it: an admin's order or a policy violation */
  readonly reason: string;
}

/** The body of `POST /v1/platform/products/{product}/admin/delete`. */
export interface AdminDeleteProductBody {
  /** the administrator who orders it, by the version 7 id the control plane's ledger records them under; left out by an admin console older than this field */
  readonly admin?: string;
  /** why the administration orders it: an admin's order or a policy violation */
  readonly reason: string;
}

/** The body of `POST /v1/platform/products/{product}/admin/rollback`. */
export interface AdminRollbackProductBody {
  /** the administrator who orders it, by the version 7 id the control plane's ledger records them under; left out by an admin console older than this field */
  readonly admin?: string;
  /** why the administration orders it: an admin's order or a policy violation */
  readonly reason: string;
}

/** The body of `POST /v1/platform/products/{product}/members/{member}/remove`. */
export interface RemoveMemberBody {
  readonly developer: string;
}

/** Sent as `issuers`. */
export interface TokenIssuerBody {
  /** the client id the issuer's ID tokens must name in aud */
  readonly audience: string;
  /** the https address of the issuer's OpenID Connect discovery document */
  readonly discovery: string;
  /** the issuer's iss, exactly as its ID tokens name it */
  readonly issuer: string;
}

/** The body of `POST /v1/products/{product}/walls/{wall}/token-keys`. */
export interface AddTokenKeyBody {
  readonly issuerFact: string;
  readonly issuers: readonly TokenIssuerBody[];
  /** the name of the agent kind in force on the wall that a user is started under */
  readonly kind: string;
  /** another grant node of the wall a user who signs in for the first time joins */
  readonly moreRoles: readonly string[];
  /** an origin a sign-in may come from: scheme, host and port, as a browser sends Origin */
  readonly origins: readonly string[];
  readonly role: string;
  readonly subjectFact: string;
  /** the sensitive fact of the kind that keeps the ID token of each device's sign-in */
  readonly tokenFact?: string;
}

/** The body of `POST /v1/products/{product}/walls/{wall}/token-keys/{publishable}/settings`. */
export interface TokenKeySettingsBody {
  readonly issuerFact: string;
  readonly issuers: readonly TokenIssuerBody[];
  /** the name of the agent kind in force on the wall that a user is started under */
  readonly kind: string;
  /** another grant node of the wall a user who signs in for the first time joins */
  readonly moreRoles: readonly string[];
  /** an origin a sign-in may come from: scheme, host and port, as a browser sends Origin */
  readonly origins: readonly string[];
  readonly role: string;
  readonly subjectFact: string;
  /** the sensitive fact of the kind that keeps the ID token of each device's sign-in */
  readonly tokenFact?: string;
}

/** The body of `POST /v1/products/{product}/walls/{wall}/sign-in`. */
export interface SignInBody {
  /** the 32 public bytes of the Ed25519 key the browser made */
  readonly public: string;
  readonly publishable: string;
  /** the OpenID Connect ID token, its nonce base64url(SHA-256(public)) */
  readonly token: string;
}

/** The body of `POST /v1/products/{product}/walls/{wall}/effects/reserve`, `POST /v1/products/{product}/walls/{wall}/effects/confirm`, `POST /v1/products/{product}/walls/{wall}/effects/release`, `POST /v1/products/{product}/walls/{wall}/effects/reconcile`. */
export interface EffectBody {
  /** the stable operation key text, 1 to 255 bytes, tied to the operation identity */
  readonly key: string;
}

/** The body of `POST /v1/products/{product}/walls/{wall}/acts`: one of its forms. */
export type ActsBody = ActBody | BodyActBody;
