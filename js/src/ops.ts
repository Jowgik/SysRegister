// The answers of a wall's operations routes (contract 16; crates/serve/src/ops.rs): the acts list, the webhook endpoints, the readiness
// runs, the export and the verify check, each read field by field as the front writes it. A field the front writes another way is a
// `WireError`; nothing here is filled in for an absent field.

import { Id, parseId } from "./id.js";
import { Fields, WireError } from "./json.js";
import { fromBase64 } from "./octets.js";
import { HASH_BYTES } from "./sizes.js";
import { VerifySubject } from "./wire.js";

/** The filters of `GET /v1/walls/{wall}/acts` (crates/serve/src/ops.rs `parse_query`): each one set narrows the list. A time is the
 * front's UTC second, `YYYY-MM-DDTHH:MM:SSZ`; the front refuses another form with its own code. */
export interface ActsFilter {
  readonly agent?: Id;
  readonly code?: string;
  readonly from?: string;
  readonly to?: string;
}

/** The names of the acts list's filters, as the front's query names them (crates/serve/src/route.rs `AGENT_FILTER` to `TO_FILTER`), in
 * the order the SDK writes them. */
export const ACTS_FILTERS = ["agent", "code", "from", "to"] as const satisfies readonly (keyof ActsFilter)[];

/** The query text of `filter`, each set filter as `name=value` with its value percent-encoded, in the order of `ACTS_FILTERS`; null
 * when no filter is set, so the target carries no `?`. */
export function actsQuery(filter: ActsFilter): string | null {
  const pairs: string[] = [];
  for (const name of ACTS_FILTERS) {
    const value = filter[name];
    if (value !== undefined) {
      pairs.push(`${name}=${encodeURIComponent(value)}`);
    }
  }
  return pairs.length === 0 ? null : pairs.join("&");
}

/** One act of the list (`ActRowAnswer`): `code` is the refusal's code, null for an accepted act; `words` and `next` are empty for one. */
export interface ActRow {
  readonly id: Id;
  readonly at: string;
  readonly agent: Id;
  readonly outcome: "accepted" | "refused";
  readonly code: string | null;
  readonly words: string;
  readonly next: string;
}

/** `GET /v1/walls/{wall}/acts` (`ActsAnswer`): the wall's acts in sealed order. */
export interface ActsList {
  readonly acts: readonly ActRow[];
}

/** One delivery of a webhook endpoint (`DeliveryAnswer`): `httpStatus` is null when no endpoint answered. */
export interface Delivery {
  readonly at: string;
  readonly outcome: "delivered" | "failed";
  readonly httpStatus: number | null;
  readonly attempts: number;
}

/** One webhook endpoint (`WebhookAnswer`). */
export interface Webhook {
  readonly id: Id;
  readonly url: string;
  readonly signingKeyId: Id;
  readonly deliveries: readonly Delivery[];
}

/** `GET /v1/walls/{wall}/webhooks` (`WebhooksAnswer`). */
export interface Webhooks {
  readonly webhooks: readonly Webhook[];
}

/** One readiness check (`CheckAnswer`): its number from 1 to 6. */
export interface ReadinessCheck {
  readonly number: number;
  readonly outcome: "passed" | "failed";
  readonly words: string;
}

/** One readiness run (`ReadinessRunAnswer`): `closedAt` is null while the run is open. */
export interface ReadinessRun {
  readonly id: Id;
  readonly version: number;
  readonly openedAt: string;
  readonly closedAt: string | null;
  readonly checks: readonly ReadinessCheck[];
}

/** `GET /v1/walls/{wall}/readiness-runs` (`ReadinessRunsAnswer`). */
export interface ReadinessRuns {
  readonly runs: readonly ReadinessRun[];
}

/** One kind's table in an export (`ExportKindAnswer`). */
export interface ExportTable {
  readonly kind: string;
  readonly table: string;
  readonly historyTable: string;
  readonly rows: number;
}

/** `POST /v1/walls/{wall}/exports` (`ExportAnswer`). The front of contract 17 refuses every export with JG1595 (no export design). */
export interface ExportMade {
  readonly id: Id;
  readonly madeAt: string;
  readonly tables: readonly ExportTable[];
  readonly download: string;
}

/** `POST /v1/walls/{wall}/verify` (`VerifyAnswer`): `headRoot` is the signed head's 32 bytes. */
export interface Verified {
  readonly kind: VerifySubject;
  readonly id: Id;
  readonly headSealedAt: string;
  readonly headRoot: Uint8Array;
  readonly holds: boolean;
  readonly words: string;
}

/** The field `name` when it is one of `cases`. */
function oneOf<T extends string>(fields: Fields, name: string, cases: readonly T[]): T {
  const text = fields.text(name);
  const found = cases.find((each) => each === text);
  if (found === undefined) {
    throw new WireError(fields.where, `${name} ${JSON.stringify(text)} is none of ${cases.join(", ")}`);
  }
  return found;
}

function textOrNull(fields: Fields, name: string): string | null {
  return fields.isNull(name) ? null : fields.text(name);
}

function numberOrNull(fields: Fields, name: string): number | null {
  return fields.isNull(name) ? null : fields.number(name);
}

export function actsListOf(fields: Fields): ActsList {
  return {
    acts: fields.list("acts").map((each) => ({
      id: parseId(each.text("id")),
      at: each.text("at"),
      agent: parseId(each.text("agent")),
      outcome: oneOf(each, "outcome", ["accepted", "refused"] as const),
      code: textOrNull(each, "code"),
      words: each.text("words"),
      next: each.text("next"),
    })),
  };
}

export function webhookOf(fields: Fields): Webhook {
  return {
    id: parseId(fields.text("id")),
    url: fields.text("url"),
    signingKeyId: parseId(fields.text("signingKeyId")),
    deliveries: fields.list("deliveries").map((each) => ({
      at: each.text("at"),
      outcome: oneOf(each, "outcome", ["delivered", "failed"] as const),
      httpStatus: numberOrNull(each, "httpStatus"),
      attempts: each.number("attempts"),
    })),
  };
}

export function webhooksOf(fields: Fields): Webhooks {
  return { webhooks: fields.list("webhooks").map(webhookOf) };
}

export function readinessRunOf(fields: Fields): ReadinessRun {
  return {
    id: parseId(fields.text("id")),
    version: fields.number("version"),
    openedAt: fields.text("openedAt"),
    closedAt: textOrNull(fields, "closedAt"),
    checks: fields.list("checks").map((each) => ({ number: each.number("number"), outcome: oneOf(each, "outcome", ["passed", "failed"] as const), words: each.text("words") })),
  };
}

export function readinessRunsOf(fields: Fields): ReadinessRuns {
  return { runs: fields.list("runs").map(readinessRunOf) };
}

export function exportMadeOf(fields: Fields): ExportMade {
  return {
    id: parseId(fields.text("id")),
    madeAt: fields.text("madeAt"),
    tables: fields.list("tables").map((each) => ({ kind: each.text("kind"), table: each.text("table"), historyTable: each.text("historyTable"), rows: each.number("rows") })),
    download: fields.text("download"),
  };
}

export function verifiedOf(fields: Fields): Verified {
  const headRoot = fromBase64(fields.text("headRoot"));
  if (headRoot.length !== HASH_BYTES) {
    throw new WireError(fields.where, `headRoot holds ${headRoot.length} bytes, not the signed head's ${HASH_BYTES}`);
  }
  return {
    kind: oneOf(fields, "kind", ["record", "act"] as const),
    id: parseId(fields.text("id")),
    headSealedAt: fields.text("headSealedAt"),
    headRoot,
    holds: fields.boolean("holds"),
    words: fields.text("words"),
  };
}
